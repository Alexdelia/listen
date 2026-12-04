use std::path::Path;

use listen_index::{self as index, keep};

use miette::miette;

use crate::{
	ask,
	declaration::{Entry, parse},
};

use super::declared;

pub(super) struct Local {
	pub entry: Vec<Entry>,
	pub index: index::Index,
}

pub(super) fn ready() -> bool {
	listen_cache::root().is_ok_and(|cache| index::ready(&cache))
}

pub(super) fn open(path: &Path) -> miette::Result<Local> {
	let entry = parse::parse(path)?;
	let cache = listen_cache::root()?;
	let index = index::ensure(
		&declared::seed(&entry),
		&index::Source {
			cache: &cache,
			clock: &listen_clock::Wall,
			keep: keep::requested(),
			over: index::OVER,
			run: &listen_process::System,
		},
		&mut listen_terminal::Complaint,
		&ask::Terminal(console::Term::stderr()),
	)?;

	Ok(Local { entry, index })
}

pub(super) fn standing(path: &Path) -> miette::Result<Local> {
	let entry = parse::parse(path)?;
	let index = index::standing(&listen_cache::root()?)?.ok_or_else(|| {
		miette!(
			help = "run once without --json to build or finish it",
			"no index ready to read as it stands"
		)
	})?;

	Ok(Local { entry, index })
}
