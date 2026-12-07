use std::io::Write;

use console::Term;
use listen_clock::Clock;
use listen_index::{self as index, keep};
use listen_process::Run;
use miette::miette;
use ureq::Agent;

use crate::{
	ask,
	declaration::{Entry, parse},
	place::Place,
};

use super::declared;

pub(super) struct Local {
	pub entry: Vec<Entry>,
	pub index: index::Index,
}

pub(super) fn open(
	place: &Place<'_>,
	agent: &Agent,
	clock: &dyn Clock,
	run: &dyn Run,
	err: &mut (dyn Write + Send),
	term: &Term,
) -> miette::Result<Local> {
	let entry = parse::parse(place.declaration)?;

	index::ensure(
		&declared::seed(&entry),
		&index::Source {
			agent,
			cache: place.cache,
			clock,
			keep: keep::requested(),
			over: index::OVER,
			run,
		},
		err,
		&ask::Terminal(term.clone()),
	)
	.map(|index| Local { entry, index })
}

pub(super) fn standing(place: &Place<'_>) -> miette::Result<Local> {
	let entry = parse::parse(place.declaration)?;

	index::standing(place.cache)?
		.ok_or_else(|| {
			miette!(
				help = "run once without --json to build or finish it",
				"no index ready to read as it stands"
			)
		})
		.map(|index| Local { entry, index })
}
