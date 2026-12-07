use std::{io::Write, path::Path};

use console::style;
use miette::{IntoDiagnostic as _, miette};

use super::{super::progress, library, scan::Scan, seed, stage::Stage};

const MIN_OWN_COVERAGE_PERCENT: i64 = 50;
const MIN_OWN_MARGIN_PERCENT: i64 = 150;

#[derive(Clone, Copy)]
pub(super) struct Listener {
	pub known: Option<u32>,
	pub named: Option<u32>,
}

pub(super) fn of(
	scan: &Scan<'_>,
	library: &Path,
	declared: usize,
	listener: Listener,
	err: &mut dyn Write,
) -> miette::Result<u32> {
	if let Some(named) = listener.named {
		return said_named(err, named).map(|()| named);
	}

	let ranked = seeded(scan, library)?;

	let Some((own, seed)) = ranked.first().copied() else {
		return Err(no_overlap());
	};
	let runner_up = ranked.get(1).map_or(0, |&(_, plays)| plays);

	if separated(seed, runner_up, declared) {
		return said_singled(err, own, coverage(seed, declared), runner_up).map(|()| own);
	}

	let Some(known) = listener.known else {
		return Err(ambiguous(own, seed, runner_up));
	};

	said_known(err, known).map(|()| known)
}

fn seeded(scan: &Scan<'_>, library: &Path) -> miette::Result<Vec<(u32, i64)>> {
	scan.stage(Stage::Own).map_or_else(Err, |bar| {
		scan.with(|db| top(db, library)).inspect(|_| bar.inc(1))
	})
}

fn top(db: &duckdb::Connection, library: &Path) -> miette::Result<Vec<(u32, i64)>> {
	db.prepare(&format!(
		"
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
	.and_then(|mut statement| {
		statement
			.query_map([], |row| {
				row.get::<_, u32>(0)
					.map_or_else(Err, |own| row.get::<_, i64>(1).map(|plays| (own, plays)))
			})
			.map_or_else(Err, Iterator::collect)
	})
	.into_diagnostic()
}

pub(super) fn coverage(seed: i64, declared: usize) -> i64 {
	let total = i64::try_from(declared).unwrap_or(i64::MAX).max(1);

	seed.saturating_mul(100).div_euclid(total)
}

pub(super) fn separated(seed: i64, runner_up: i64, declared: usize) -> bool {
	coverage(seed, declared) >= MIN_OWN_COVERAGE_PERCENT
		&& seed.saturating_mul(100) >= runner_up.saturating_mul(MIN_OWN_MARGIN_PERCENT)
}

fn said_named(err: &mut dyn Write, named: u32) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"{}{}{}",
			style("own listenbrainz user ").dim(),
			style(named).dim().bold(),
			style(": what the listens dump names").dim()
		),
	)
}

fn said_singled(err: &mut dyn Write, own: u32, share: i64, runner_up: i64) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"{}{}{}{}{}{}",
			style("own listenbrainz user ").dim(),
			style(own).dim().bold(),
			style(": ").dim(),
			style(format!("{share}%")).dim().bold(),
			style(
				" of declared library, \
			runner up "
			)
			.dim(),
			style(runner_up).dim().bold()
		),
	)
}

fn said_known(err: &mut dyn Write, known: u32) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"{}{}",
			style("declaration no longer singles out a listener, keeping known own user ").dim(),
			style(known).dim().bold()
		),
	)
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
