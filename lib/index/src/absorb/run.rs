use std::{io::Write, path::Path};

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

use crate::{
	Source,
	board::Board,
	decide::Decide,
	dump::{self, Pending},
	index::{self, Meta},
};

const ABSORBING: &str = "incremental dump to absorb";

pub(crate) fn run(
	dir: &Path,
	meta: &Meta,
	pending: &[Pending],
	source: &Source<'_>,
	err: &mut (dyn Write + Send),
	decide: &dyn Decide,
) -> miette::Result<()> {
	let root = dump::root(source.cache)?;
	let work = work::open(dir, meta.covered())?;
	let mut reach = work::reach(&work, meta);

	let left = left(pending, &reach)?;
	resuming(pending, &left, err)?;

	if !dump::offered(err, &left, ABSORBING, decide)? {
		return Ok(());
	}

	dump::room(&root, &left, dump::AT_ONCE)?;

	let db = index::session::of(&work)?;

	Board::of(source.clock, &stage::PLAN, &dump::chain(&left)).map_or_else(Err, |board| {
		chain::each(
			&board,
			&root,
			&left,
			source,
			err,
			&mut |incremental, writer| {
				taken(&db, &work, &mut reach, incremental, source.keep, writer)
			},
		)?;

		if !work::folded(&work, LIBRARY) {
			return skipped(dir, meta, &reach, err);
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
			source.clock,
			source.keep,
			err,
		)
	})
}
