mod place;
#[cfg(test)]
mod place_test;

use std::{
	any::Any,
	fs,
	io::Write as _,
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

use place::{adopted, discard, held, loaded, resumed, settled, spans};

use super::{
	Adopt, assemble,
	limit::{self, Limit},
	part::{self, Part},
	plan::Shape,
	state::{self, State},
	wire::{self, Failure, Wire},
};

pub(super) struct Fetch<'fetch> {
	pub adopt: Adopt,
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

	let kept = if fresh && matches!(fetch.adopt, Adopt::Allowed) {
		adopted(fetch, &state_path, &part_list, state)?
	} else {
		state
	};
	let saved = resumed(&state_path, &part_list, kept)?;

	bar.set_position(held(&part_list));

	let outcome = run(fetch, &state_path, &saved, &part_list, bar);

	if matches!(&outcome, Err(Failure::Changed(_))) {
		discard(fetch.into, &saved);
	}

	outcome?;
	assemble::pulled(fetch.into, &part_list, fetch.size)?;
	drop(fs::remove_file(&state_path));
	bar.set_position(fetch.size);

	Ok(())
}

fn checkpoint(worker: &Worker<'_>, file: &fs::File, done: u64, shape: Shape) -> miette::Result<()> {
	if !due(worker, done, shape.checkpoint) {
		return Ok(());
	}

	worker.part.sync(file)?;

	synced(worker, done)
}

fn due(worker: &Worker<'_>, done: u64, checkpoint: u64) -> bool {
	lock(worker.state)
		.part_list
		.get(worker.index)
		.is_some_and(|saved| done.saturating_sub(saved.synced) >= checkpoint)
}

fn synced(worker: &Worker<'_>, done: u64) -> miette::Result<()> {
	let mut held = lock(worker.state);

	if let Some(saved) = held.part_list.get_mut(worker.index) {
		saved.synced = done;
	}

	written(worker.path, held)
}

fn written(path: &Path, held: MutexGuard<'_, State>) -> miette::Result<()> {
	let outcome = state::save(path, &held);
	drop(held);
	outcome
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
	state.lock().unwrap_or_else(PoisonError::into_inner)
}

fn panicked(_panic: Box<dyn Any + Send>) -> miette::Report {
	miette!("a transfer worker panicked")
}

fn part_pulled(fetch: &Fetch<'_>, wire: &Wire<'_>, worker: &Worker<'_>) -> Result<(), Failure> {
	let outcome = pulled_part(fetch, wire, worker);

	if outcome.is_err() {
		worker.failed.store(true, Ordering::Release);
	}

	outcome
}

fn pulled_part(fetch: &Fetch<'_>, wire: &Wire<'_>, worker: &Worker<'_>) -> Result<(), Failure> {
	let mut file = worker.part.open()?;
	let mut at = worker.part.span.start.saturating_add(worker.part.len());

	while at < worker.part.span.end {
		if worker.failed.load(Ordering::Acquire) {
			return Ok(());
		}

		let end = at
			.saturating_add(fetch.shape.chunk)
			.min(worker.part.span.end);
		let body = wire::pulled(wire, fetch.clock, fetch.url, &(at..end))?;

		file.write_all(&body)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot write {}", worker.part.path.display()))?;

		let written = u64::try_from(body.len()).unwrap_or(0);
		at = at.saturating_add(written);
		worker.bar.inc(written);
		checkpoint(
			worker,
			&file,
			at.saturating_sub(worker.part.span.start),
			fetch.shape,
		)?;
	}

	Ok(())
}

fn run(
	fetch: &Fetch<'_>,
	path: &Path,
	state: &State,
	part_list: &[Part],
	bar: &ProgressBar,
) -> Result<(), Failure> {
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

pub(in crate::dump) fn pulled(
	adopt: Adopt,
	agent: &Agent,
	clock: &dyn Clock,
	into: &Path,
	size: u64,
	url: &str,
	bar: &ProgressBar,
) -> miette::Result<()> {
	fetch(
		&Fetch {
			adopt,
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
