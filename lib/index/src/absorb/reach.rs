use std::{io::Write, path::Path};

use console::style;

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
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()> {
	walked(db, work, reach, incremental, keep, err)?;
	reach.through = Some(incremental.number);
	work::reached(work, reach, keep, err)
}

fn walked(
	db: &duckdb::Connection,
	work: &Path,
	reach: &mut Reach,
	incremental: &Incremental,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()> {
	let covered = dump::reach(&reach.covered)?;
	let start = dump::reach(&incremental.start)?;

	if start < covered {
		return overlapping(reach, incremental, covered, err);
	}

	if start > covered {
		lost(reach, &incremental.start, err)?;
	}

	delta::fold(db, work, incremental, keep, err)?;

	reach.covered.clone_from(&incremental.end);
	reach.absorbed = reach.absorbed.saturating_add(1);

	Ok(())
}

fn lost(reach: &mut Reach, start: &str, err: &mut dyn Write) -> miette::Result<()> {
	progress::say(
		err,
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
		to: start.to_owned(),
	});

	Ok(())
}

fn overlapping(
	reach: &mut Reach,
	incremental: &Incremental,
	covered: u64,
	err: &mut dyn Write,
) -> miette::Result<()> {
	progress::say(
		err,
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

	lost(reach, &incremental.end, err)?;
	reach.covered.clone_from(&incremental.end);

	Ok(())
}
