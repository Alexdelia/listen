mod chain;
#[cfg(test)]
mod chain_test;
mod incremental;
#[cfg(test)]
mod incremental_test;
mod listen;
mod listener;
#[cfg(test)]
mod listener_test;
mod music_brainz;
#[cfg(test)]
mod music_brainz_test;
mod rsync;
mod space;
#[cfg(test)]
mod space_test;
mod stage;
#[cfg(test)]
mod stage_test;
mod stamp;
#[cfg(test)]
mod stamp_test;

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use miette::{IntoDiagnostic, WrapErr};

use console::style;
use listen_cache as cache;

use crate::{board::Chain, decide::Decide, progress};

pub(super) use chain::{AT_ONCE, Bar, each};
pub(super) use incremental::{Incremental, Pending};
pub(super) use listen::Listen;
pub(super) use listener::Search;

use listen::Offer;

const DIR: &str = "dump";

const NO_INDEX: Offer = Offer {
	reason: "no index yet, the whole dump is read once to build one",
	default: true,
};

const HOLED: Offer = Offer {
	reason: "the index has a hole no incremental can fill, only a full dump repairs it",
	default: false,
};

pub(super) fn root() -> miette::Result<PathBuf> {
	let root = cache::root()?.join(DIR);
	std::fs::create_dir_all(&root)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", root.display()))?;

	Ok(root)
}

pub(super) fn listen(decide: &dyn Decide) -> miette::Result<Listen> {
	let root = root()?;

	match listen::find(&root)? {
		Some(listen) => Ok(listen),
		None => listen::fetch(&root, &NO_INDEX, decide)?.ok_or_else(listen::refused),
	}
}

pub(super) fn named(username: &str, past: Option<u64>) -> miette::Result<Search> {
	listener::named(username, past)
}

pub(super) fn unpacked() -> miette::Result<Option<Listen>> {
	listen::find(&root()?)
}

pub(super) fn discard(listen: &Listen) -> miette::Result<()> {
	listen::discard(listen)
}

pub(super) fn repairable(baseline: &str) -> miette::Result<Option<String>> {
	let root = root()?;

	let Some(dump) = listen::newer_than(baseline)? else {
		return Ok(None);
	};

	if listen::declined(&root).as_deref() == Some(dump.as_str()) {
		return Ok(None);
	}

	Ok(Some(dump))
}

pub(super) fn repair(dump: &str, decide: &dyn Decide) -> miette::Result<Option<Listen>> {
	let root = root()?;
	let taken = listen::fetch_named(&root, dump, &HOLED, decide)?;

	if taken.is_none() {
		listen::decline(&root, dump)?;
	}

	Ok(taken)
}

pub(super) fn pending(covered: &str, through: Option<u32>) -> miette::Result<Vec<Pending>> {
	incremental::pending(covered, through)
}

pub(super) fn listed<T>(read: miette::Result<T>, keeping: &str) -> Option<T> {
	match read {
		Ok(read) => Some(read),
		Err(e) => {
			progress::say(format!(
				"{}\n{e:?}",
				style(format!("cannot read what is published, keeping {keeping}")).dim()
			));

			None
		}
	}
}

pub(super) fn chain(pending: &[&Pending]) -> Chain {
	Chain {
		dump: u64::try_from(pending.len()).unwrap_or_default(),
		byte: weight(pending),
	}
}

pub(super) fn offered(
	pending: &[&Pending],
	saying: &str,
	decide: &dyn Decide,
) -> miette::Result<bool> {
	if pending.is_empty() {
		return Ok(true);
	}

	progress::say(format!(
		"\n{} {}{}{}",
		style(pending.len()).dim().bold(),
		style(format!("{saying}, ")).dim(),
		style(progress::bytes(weight(pending)))
			.dim()
			.bold()
			.yellow(),
		style(", each read once then deleted").dim()
	));

	progress::confirm(decide, "download", true)
}

pub(super) fn reach(timestamp: &str) -> miette::Result<u64> {
	stamp::reach(timestamp)
}

pub(super) fn compare(timestamp: &str, against: &str) -> Option<Ordering> {
	Some(reach(timestamp).ok()?.cmp(&reach(against).ok()?))
}

pub(super) fn weight(pending: &[&Pending]) -> u64 {
	incremental::weight(pending)
}

pub(super) fn room(root: &Path, pending: &[&Pending], at_once: u64) -> miette::Result<()> {
	incremental::room(root, pending, at_once)
}

pub(super) fn artist_link(link: &Path, decide: &dyn Decide) -> miette::Result<()> {
	if link.exists() {
		return Ok(());
	}

	music_brainz::build(&root()?, link, decide)
}
