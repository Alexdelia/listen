mod artist;
mod chain;
mod delta;
mod merge;
#[cfg(test)]
mod merge_test;
mod offer;
#[cfg(test)]
mod offer_test;
mod reach;
#[cfg(test)]
mod reach_test;
mod recording;
mod recording_listener;
mod skipped;
#[cfg(test)]
mod skipped_test;
mod stage;
#[cfg(test)]
mod stage_test;
#[cfg(test)]
pub(super) mod test_support;
mod user_listen;
#[cfg(test)]
mod user_listen_test;
mod user_stat;
mod work;
#[cfg(test)]
mod work_test;

use std::path::Path;

use super::{
	board::Board,
	decide::Decide,
	dump::{self, Pending},
	index::{self, Meta},
};

use merge::merge;
use offer::{left, resuming};
use reach::taken;
use skipped::skipped;
use work::LIBRARY;

const ABSORBING: &str = "incremental dump to absorb";

pub(super) fn run(
	dir: &Path,
	meta: &Meta,
	pending: &[Pending],
	decide: &dyn Decide,
) -> miette::Result<()> {
	let root = dump::root()?;
	let work = work::open(dir, meta.covered())?;
	let mut reach = work::reach(&work, meta);

	let left = left(pending, &reach)?;
	resuming(pending, &left);

	if !dump::offered(&left, ABSORBING, decide)? {
		return Ok(());
	}

	dump::room(&root, &left, dump::AT_ONCE)?;

	let db = index::session::of(&work)?;
	let board = Board::of(&stage::PLAN, &dump::chain(&left))?;

	chain::each(&board, &root, &left, |incremental| {
		taken(&db, &work, &mut reach, incremental)
	})?;

	if !work::folded(&work, LIBRARY) {
		return skipped(dir, meta, &reach);
	}

	merge(&db, &board, dir, &work, meta, reach)
}
