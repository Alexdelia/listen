use std::path::Path;

use listen_clock::Wall;
use listen_terminal::Complaint;

use crate::{
	board::Board,
	decide::Decide,
	dump::{self, Pending},
	index::{self, Meta},
	keep,
};

use super::{
	chain,
	held::Held,
	merge::merge,
	offer::{left, resuming},
	reach::taken,
	skipped::skipped,
	stage,
	work::{self, LIBRARY},
};

const ABSORBING: &str = "incremental dump to absorb";

pub(crate) fn run(
	dir: &Path,
	meta: &Meta,
	pending: &[Pending],
	decide: &dyn Decide,
) -> miette::Result<()> {
	let root = dump::root(&listen_cache::root()?)?;
	let work = work::open(dir, meta.covered())?;
	let mut reach = work::reach(&work, meta);

	let left = left(pending, &reach)?;
	resuming(pending, &left, &mut Complaint)?;

	if !dump::offered(&mut Complaint, &left, ABSORBING, decide)? {
		return Ok(());
	}

	dump::room(&root, &left, dump::AT_ONCE)?;

	let db = index::session::of(&work)?;
	let board = Board::of(&Wall, &stage::PLAN, &dump::chain(&left))?;

	chain::each(&board, &root, &left, |incremental| {
		taken(&db, &work, &mut reach, incremental, &mut Complaint)
	})?;

	if !work::folded(&work, LIBRARY) {
		return skipped(dir, meta, &reach, &mut Complaint);
	}

	merge(
		&db,
		&board,
		&Held {
			index: dir,
			meta,
			work: &work,
		},
		reach,
		&Wall,
		keep::requested(),
		&mut Complaint,
	)
}
