use std::{
	any::Any,
	fs,
	io::Write as _,
	ops::Range,
	path::Path,
	sync::{
		Mutex, MutexGuard, PoisonError,
		atomic::{AtomicBool, Ordering},
	},
	thread,
};

use indicatif::ProgressBar;
use listen_clock::Clock;
use miette::{IntoDiagnostic as _, WrapErr as _, miette};
use ureq::Agent;

use super::{
	assemble,
	limit::{self, Limit},
	part::{self, Part},
	plan::Shape,
	state::{self, State},
	wire::{self, Wire},
};

pub(super) struct Fetch<'fetch> {
	pub agent: &'fetch Agent,
	pub clock: &'fetch dyn Clock,
	pub into: &'fetch Path,
	pub limit: &'fetch Limit,
	pub shape: Shape,
	pub size: u64,
	pub url: &'fetch str,
}

struct Worker<'worker> {
	pub bar: &'worker ProgressBar,
	pub failed: &'worker AtomicBool,
	pub index: usize,
	pub part: &'worker Part,
	pub path: &'worker Path,
	pub state: &'worker Mutex<State>,
}

pub(super) fn fetch(fetch: &Fetch<'_>, bar: &ProgressBar) -> miette::Result<()> {
	if settled(fetch) {
		return Ok(());
	}

	let state_path = state::path(fetch.into);
	let (state, fresh) = loaded(fetch, &state_path)?;
	let part_list = part::of(fetch.into, &spans(&state));

	let kept = if fresh {
		adopted(fetch, &state_path, &part_list, state)?
	} else {
		state
	};
	let saved = resumed(&state_path, &part_list, kept)?;

	bar.set_position(held(&part_list));
	run(fetch, &state_path, &saved, &part_list, bar)?;
	assemble::pulled(fetch.into, &part_list)?;
	drop(fs::remove_file(&state_path));
	bar.set_position(fetch.size);

	Ok(())
}

fn adopted(
	fetch: &Fetch<'_>,
	path: &Path,
	part_list: &[Part],
	mut state: State,
) -> miette::Result<State> {
	let Some(part) = part_list.first() else {
		return Ok(state);
	};
	let kept = part::adopt(fetch.into, part)?;

	if let Some(saved) = state.part_list.first_mut() {
		saved.synced = kept;
	}

	state::save(path, &state)?;

	Ok(state)
}

fn checkpoint(worker: &Worker<'_>, file: &fs::File, at: u64, shape: Shape) -> miette::Result<()> {
	if !due(worker, at, shape.checkpoint) {
		return Ok(());
	}

	worker.part.sync(file)?;

	synced(worker, at)
}

fn due(worker: &Worker<'_>, at: u64, checkpoint: u64) -> bool {
	lock(worker.state)
		.part_list
		.get(worker.index)
		.is_some_and(|saved| at.saturating_sub(saved.synced) >= checkpoint)
}

#[expect(
	clippy::significant_drop_tightening,
	reason = "the state is written under the lock every part checkpoints through"
)]
fn synced(worker: &Worker<'_>, at: u64) -> miette::Result<()> {
	let mut held = lock(worker.state);

	if let Some(saved) = held.part_list.get_mut(worker.index) {
		saved.synced = at;
	}

	state::save(worker.path, &held)
}

fn discard(archive: &Path, state: &State) {
	for part in part::of(archive, &spans(state)) {
		drop(fs::remove_file(&part.path));
	}
	drop(fs::remove_file(state::path(archive)));
}

fn held(part_list: &[Part]) -> u64 {
	part_list.iter().map(Part::len).fold(0, u64::saturating_add)
}

fn loaded(fetch: &Fetch<'_>, path: &Path) -> miette::Result<(State, bool)> {
	let Some(state) = state::load(path)? else {
		return Ok((State::new(fetch.url, fetch.size, fetch.shape), true));
	};

	if state.matches(fetch.url, fetch.size) {
		return Ok((state, false));
	}

	discard(fetch.into, &state);

	Ok((State::new(fetch.url, fetch.size, fetch.shape), true))
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
	state.lock().unwrap_or_else(PoisonError::into_inner)
}

fn panicked(_panic: Box<dyn Any + Send>) -> miette::Report {
	miette!("a transfer worker panicked")
}

fn part_pulled(fetch: &Fetch<'_>, wire: &Wire<'_>, worker: &Worker<'_>) -> miette::Result<()> {
	let mut file = worker.part.open()?;
	let mut at = worker.part.span.start.saturating_add(worker.part.len());

	while at < worker.part.span.end {
		if worker.failed.load(Ordering::Acquire) {
			return Ok(());
		}

		let end = at
			.saturating_add(fetch.shape.chunk)
			.min(worker.part.span.end);
		let body = wire::pulled(wire, fetch.clock, fetch.url, &(at..end))
			.inspect_err(|_ignored| worker.failed.store(true, Ordering::Release))?;

		file.write_all(&body)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot write {}", worker.part.path.display()))?;

		let done = u64::try_from(body.len()).unwrap_or(0);
		at = at.saturating_add(done);
		worker.bar.inc(done);
		checkpoint(worker, &file, at, fetch.shape)?;
	}

	Ok(())
}

fn resumed(path: &Path, part_list: &[Part], mut state: State) -> miette::Result<State> {
	for (part, saved) in part_list.iter().zip(state.part_list.iter_mut()) {
		let synced = saved.synced.min(part.len());

		part.truncate(synced)?;
		saved.synced = synced;
	}

	state::save(path, &state)?;

	Ok(state)
}

fn run(
	fetch: &Fetch<'_>,
	path: &Path,
	state: &State,
	part_list: &[Part],
	bar: &ProgressBar,
) -> miette::Result<()> {
	let shared = Mutex::new(state.clone());
	let failed = AtomicBool::new(false);
	let wire = Wire {
		agent: fetch.agent,
		limit: fetch.limit,
		size: fetch.size,
	};
	let again = (&shared, &failed, &wire);

	thread::scope(|scope| {
		let handle_list: Vec<_> = part_list
			.iter()
			.enumerate()
			.map(|(index, part)| {
				scope.spawn(move || {
					part_pulled(
						fetch,
						again.2,
						&Worker {
							bar,
							failed: again.1,
							index,
							part,
							path,
							state: again.0,
						},
					)
				})
			})
			.collect();

		for handle in handle_list {
			handle.join().map_err(panicked)??;
		}

		Ok(())
	})
}

fn settled(fetch: &Fetch<'_>) -> bool {
	let Ok(meta) = fs::metadata(fetch.into) else {
		return false;
	};

	if meta.len() != fetch.size {
		return false;
	}

	for part in part::of(fetch.into, &super::plan::split(fetch.size, fetch.shape)) {
		drop(fs::remove_file(&part.path));
	}
	drop(fs::remove_file(state::path(fetch.into)));

	true
}

fn spans(state: &State) -> Vec<Range<u64>> {
	state
		.part_list
		.iter()
		.map(|saved| saved.start..saved.end)
		.collect()
}

pub(in crate::dump) fn pulled(
	agent: &Agent,
	clock: &dyn Clock,
	into: &Path,
	size: u64,
	url: &str,
	bar: &ProgressBar,
) -> miette::Result<()> {
	fetch(
		&Fetch {
			agent,
			clock,
			into,
			limit: limit::shared(),
			shape: Shape::DEFAULT,
			size,
			url,
		},
		bar,
	)
}
