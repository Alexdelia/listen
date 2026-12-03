use std::path::Path;

use console::style;
use listen_terminal::Complaint;

use super::{
	super::{
		dump::{self, Incremental},
		index::Gap,
		progress,
	},
	delta,
	work::{self, Reach},
};

pub(super) fn taken(
	db: &duckdb::Connection,
	work: &Path,
	reach: &mut Reach,
	incremental: &Incremental,
) -> miette::Result<()> {
	walked(db, work, reach, incremental)?;

	reach.through = Some(incremental.number);

	work::reached(work, reach)
}

fn walked(
	db: &duckdb::Connection,
	work: &Path,
	reach: &mut Reach,
	incremental: &Incremental,
) -> miette::Result<()> {
	let covered = dump::reach(&reach.covered)?;
	let start = dump::reach(&incremental.start)?;

	if start < covered {
		return overlapping(reach, incremental, covered);
	}

	if start > covered {
		lost(reach, &incremental.start)?;
	}

	delta::fold(db, work, incremental)?;

	reach.covered.clone_from(&incremental.end);
	reach.absorbed += 1;

	Ok(())
}

fn lost(reach: &mut Reach, start: &str) -> miette::Result<()> {
	progress::say(
		&mut Complaint,
		format!(
			"{}{}{}{}{}",
			style("nothing published covers ").yellow(),
			style(&reach.covered).bold().yellow(),
			style(" to ").yellow(),
			style(start).bold().yellow(),
			style(
				", \
		those listens are out of reach"
			)
			.yellow()
		),
	)?;

	reach.gap.push(Gap {
		from: reach.covered.clone(),
		to: start.to_string(),
	});

	Ok(())
}

fn overlapping(reach: &mut Reach, incremental: &Incremental, covered: u64) -> miette::Result<()> {
	progress::say(
		&mut Complaint,
		format!(
			"{}{}",
			style(&incremental.name).bold().yellow(),
			style(
				" reaches back into what the index already holds, \
		skipped rather than counted twice"
			)
			.yellow()
		),
	)?;

	if dump::reach(&incremental.end)? <= covered {
		return Ok(());
	}

	lost(reach, &incremental.end)?;
	reach.covered.clone_from(&incremental.end);

	Ok(())
}
