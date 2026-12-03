use std::io::Write;

use listen_cache as cache;

use crate::decide::Decide;

use super::{
	listen::{self, Listen, Offer},
	root::root,
};

const NO_INDEX: Offer = Offer {
	reason: "no index yet, the whole dump is read once to build one",
	default: true,
};

const HOLED: Offer = Offer {
	reason: "the index has a hole no incremental can fill, only a full dump repairs it",
	default: false,
};

pub(crate) fn listen(decide: &dyn Decide) -> miette::Result<Listen> {
	let root = root(&cache::root()?)?;

	match listen::find(&root)? {
		Some(listen) => Ok(listen),
		None => listen::fetch(&root, &NO_INDEX, decide)?.ok_or_else(listen::refused),
	}
}

pub(crate) fn unpacked() -> miette::Result<Option<Listen>> {
	listen::find(&root(&cache::root()?)?)
}

pub(crate) fn discard(err: &mut dyn Write, listen: &Listen, keep: bool) -> miette::Result<()> {
	listen::discard(err, listen, keep)
}

pub(crate) fn repairable(baseline: &str) -> miette::Result<Option<String>> {
	let root = root(&cache::root()?)?;

	let Some(dump) = listen::newer_than(baseline)? else {
		return Ok(None);
	};

	if listen::declined(&root).as_deref() == Some(dump.as_str()) {
		return Ok(None);
	}

	Ok(Some(dump))
}

pub(crate) fn repair(dump: &str, decide: &dyn Decide) -> miette::Result<Option<Listen>> {
	let root = root(&cache::root()?)?;
	let taken = listen::fetch_named(&root, dump, &HOLED, decide)?;

	if taken.is_none() {
		listen::decline(&root, dump)?;
	}

	Ok(taken)
}
