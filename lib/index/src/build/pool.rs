use std::path::{Path, PathBuf};

use console::style;
use listen_terminal::Complaint;
use miette::{IntoDiagnostic, miette};

use super::{super::progress, library, scan::Scan, seed, stage::Stage};

const POOL: &str = "user.parquet";

const MIN_PLAY_PER_RECORDING: u32 = 3;
const MIN_REPEATED_RECORDING: usize = 20;
const MIN_OWN_COVERAGE_PERCENT: i64 = 50;
const MIN_OWN_MARGIN_PERCENT: i64 = 150;

pub(super) struct Pool {
	pub path: PathBuf,
	pub own: u32,
}

#[derive(Clone, Copy)]
pub(super) struct Listener {
	pub named: Option<u32>,
	pub known: Option<u32>,
}

impl Pool {
	pub(super) fn read(&self) -> String {
		format!("read_parquet('{path}')", path = self.path.display())
	}
}

pub(super) fn of(
	scan: &Scan,
	library: &Path,
	declared: usize,
	listener: Listener,
) -> miette::Result<Pool> {
	let own = own(scan, library, declared, listener)?;
	let path = scan.work.join(POOL);

	scan.step(
		Stage::Pool,
		&path,
		&format!(
			r"
select user_id
from {library}
where plays >= {MIN_PLAY_PER_RECORDING} and user_id <> {own}
group by user_id
having count(*) >= {MIN_REPEATED_RECORDING}
",
			library = library::read(library)
		),
	)?;

	Ok(Pool { path, own })
}

fn own(scan: &Scan, library: &Path, declared: usize, listener: Listener) -> miette::Result<u32> {
	if let Some(named) = listener.named {
		progress::say(
			&mut Complaint,
			format!(
				"{}{}{}",
				style("own listenbrainz user ").dim(),
				style(named).dim().bold(),
				style(": what the listens dump names").dim()
			),
		)?;

		return Ok(named);
	}

	let top = seeded(scan, library)?;

	let Some((own, seed)) = top.first().copied() else {
		return Err(no_overlap());
	};
	let runner_up = top.get(1).map_or(0, |(_, seed)| *seed);

	if separated(seed, runner_up, declared) {
		progress::say(
			&mut Complaint,
			format!(
				"{}{}{}{}{}{}",
				style("own listenbrainz user ").dim(),
				style(own).dim().bold(),
				style(": ").dim(),
				style(format!("{share}%", share = coverage(seed, declared)))
					.dim()
					.bold(),
				style(
					" of declared library, \
			runner up "
				)
				.dim(),
				style(runner_up).dim().bold()
			),
		)?;

		return Ok(own);
	}

	let Some(known) = listener.known else {
		return Err(ambiguous(own, seed, runner_up));
	};

	progress::say(
		&mut Complaint,
		format!(
			"{}{}",
			style("declaration no longer singles out a listener, keeping known own user ").dim(),
			style(known).dim().bold()
		),
	)?;

	Ok(known)
}

fn seeded(scan: &Scan, library: &Path) -> miette::Result<Vec<(u32, i64)>> {
	let bar = scan.stage(Stage::Own)?;
	let db = scan.take();

	let mut statement = db
		.prepare(&format!(
			r"
select l.user_id::uinteger, count(*)::bigint
from {library} l
semi join {seed} s on s.mbid = l.mbid
group by 1
order by 2 desc
limit 2
",
			library = library::read(library),
			seed = seed::NAME
		))
		.into_diagnostic()?;

	let mut row = statement.query([]).into_diagnostic()?;
	let mut top = Vec::new();
	while let Some(row) = row.next().into_diagnostic()? {
		top.push((
			row.get::<_, u32>(0).into_diagnostic()?,
			row.get::<_, i64>(1).into_diagnostic()?,
		));
	}

	bar.inc(1);

	Ok(top)
}

pub(super) fn coverage(seed: i64, declared: usize) -> i64 {
	let declared = i64::try_from(declared).unwrap_or(i64::MAX).max(1);

	100 * seed / declared
}

pub(super) fn separated(seed: i64, runner_up: i64, declared: usize) -> bool {
	coverage(seed, declared) >= MIN_OWN_COVERAGE_PERCENT
		&& 100 * seed >= MIN_OWN_MARGIN_PERCENT * runner_up
}

fn no_overlap() -> miette::Report {
	miette!(
		help = "the dump may be incomplete, check that every parquet shard extracted",
		"no listener in the dump has played any declared recording"
	)
}

fn ambiguous(own: u32, seed: i64, runner_up: i64) -> miette::Report {
	miette!(
		help = "the index must exclude your own listen, else it recommends what you declared",
		"cannot tell which listenbrainz user is yours: {own} has {seed} \
			declared recording, next one {runner_up}"
	)
}
