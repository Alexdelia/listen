use std::path::{Path, PathBuf};

use crate::{dump::Incremental, test_support::clock::fixed};

use super::{
	super::{
		super::index::{self, Meta},
		held::Held,
		merge::merge,
		reach::taken,
		work::{self, LIBRARY, Reach},
	},
	board::board,
};

pub(in crate::absorb) fn absorb(
	index: &Path,
	meta: &Meta,
	incremental: &Incremental,
) -> miette::Result<Reach> {
	let (work, db, mut reach) = session(index, meta);
	let clock = fixed();
	let board = board(&clock);

	taken(&db, &work, &mut reach, incremental, false, &mut Vec::new())?;

	let held = reach.clone();

	if !work::folded(&work, LIBRARY) {
		return Ok(held);
	}

	merge(
		&db,
		&board,
		&Held {
			index,
			meta,
			work: &work,
		},
		reach,
		&clock,
		false,
		&mut Vec::new(),
	)
	.map(|()| held)
}

fn session(index: &Path, meta: &Meta) -> (PathBuf, duckdb::Connection, Reach) {
	let work = work::open(index, meta.covered()).unwrap();
	let db = index::session::of(&work).unwrap();
	let reach = work::reach(&work, meta);

	(work, db, reach)
}
