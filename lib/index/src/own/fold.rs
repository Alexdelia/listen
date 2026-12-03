use std::path::Path;

use console::style;
use listen_clock::Wall;
use listen_process::System;
use listen_terminal::Complaint;

use super::{
	super::{
		board::Board,
		dump::{self, Incremental, Pending},
		keep, progress,
	},
	Fold, Gap, reach, scan,
	stage::{self, Stage},
	stamped,
};

pub(super) fn run(
	db: &duckdb::Connection,
	root: &Path,
	pending: &[&Pending],
	own: u32,
	reached: &str,
	keep: &mut impl FnMut(Fold) -> miette::Result<()>,
) -> miette::Result<()> {
	let planned = Board::of(&Wall, &stage::PLAN, &dump::chain(pending))?;

	let downloading = planned.start(Stage::Download)?;
	let verifying = planned.start(Stage::Verify)?;
	let unpacking = planned.start(Stage::Unpack)?;
	let reading = planned.start(Stage::Listen)?;

	let mut reached = reached.to_string();

	dump::each(
		&System,
		&mut Complaint,
		keep::requested(),
		root,
		pending,
		&dump::Bar {
			downloading: &downloading,
			verifying: &verifying,
			unpacking: &unpacking,
			folding: &reading,
		},
		&mut |incremental| {
			let taken = taken(db, incremental, own, &reached)?;

			reached.clone_from(&taken.reached);

			keep(taken)
		},
	)
}

pub(super) fn taken(
	db: &duckdb::Connection,
	incremental: &Incremental,
	own: u32,
	reached: &str,
) -> miette::Result<Fold> {
	if !stamped(&incremental.start) || !stamped(&incremental.end) {
		unstamped(&incremental.name)?;
		return Ok(untouched(incremental, reached));
	}

	if reach::behind(reached, &incremental.start) {
		return skipped(incremental, reached);
	}

	let mut gap = Vec::new();

	if reach::lost(reached, &incremental.start) {
		out_of_reach(reached, &incremental.start)?;
		gap.push(missed(reached, &incremental.start));
	}

	let scanned = scan::of(db, &incremental.dir, own)?;

	Ok(Fold {
		reached: incremental.end.clone(),
		through: incremental.number,
		covered: scanned.covered,
		play: scanned.play,
		gap,
	})
}

fn skipped(incremental: &Incremental, reached: &str) -> miette::Result<Fold> {
	already_counted(&incremental.name)?;

	if !reach::lost(reached, &incremental.end) {
		return Ok(untouched(incremental, reached));
	}

	stays_out(reached, &incremental.end)?;

	Ok(Fold {
		reached: incremental.end.clone(),
		through: incremental.number,
		covered: 0,
		play: Vec::new(),
		gap: vec![missed(reached, &incremental.end)],
	})
}

fn untouched(incremental: &Incremental, reached: &str) -> Fold {
	Fold {
		reached: reached.to_string(),
		through: incremental.number,
		covered: 0,
		play: Vec::new(),
		gap: Vec::new(),
	}
}

fn missed(reached: &str, to: &str) -> Gap {
	Gap {
		from: reached.to_string(),
		to: to.to_string(),
	}
}

fn unstamped(name: &str) -> miette::Result<()> {
	progress::say(
		&mut Complaint,
		format!(
			"{}{}",
			style(name).bold().yellow(),
			style(
				" carries no timestamp the counts can be held against, \
		nothing of it is folded in and the window it covers is left for the next one to miss"
			)
			.yellow()
		),
	)
}

fn out_of_reach(reached: &str, start: &str) -> miette::Result<()> {
	progress::say(
		&mut Complaint,
		format!(
			"{}{}{}{}{}",
			style("nothing published covers ").yellow(),
			style(reached).bold().yellow(),
			style(" to ").yellow(),
			style(start).bold().yellow(),
			style(
				", \
		those listens stay out of the count"
			)
			.yellow()
		),
	)
}

fn already_counted(name: &str) -> miette::Result<()> {
	progress::say(
		&mut Complaint,
		format!(
			"{}{}",
			style(name).bold().yellow(),
			style(
				" reaches back into what the count already holds, \
		skipped rather than counted twice"
			)
			.yellow()
		),
	)
}

fn stays_out(reached: &str, end: &str) -> miette::Result<()> {
	progress::say(
		&mut Complaint,
		format!(
			"{}{}{}{}",
			style(reached).bold().yellow(),
			style(" to ").yellow(),
			style(end).bold().yellow(),
			style(" stays out of the count with it").yellow()
		),
	)
}
