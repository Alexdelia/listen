use std::{io::Write, path::Path};

use listen_clock::Clock;
use listen_process::Run;

use crate::decide::Decide;

use super::{
	listen::{self, Download, Listen, Offer},
	root::root,
};

const NO_INDEX: Offer = Offer {
	default: true,
	reason: "no index yet, the whole dump is read once to build one",
};

const HOLED: Offer = Offer {
	default: false,
	reason: "the index has a hole no incremental can fill, only a full dump repairs it",
};

pub(crate) fn listen(
	run: &dyn Run,
	clock: &dyn Clock,
	err: &mut dyn Write,
	keep: bool,
	cache: &Path,
	decide: &dyn Decide,
) -> miette::Result<Listen> {
	let root = root(cache)?;

	match listen::find(&root)? {
		Some(listen) => Ok(listen),
		None => listen::fetch(run, clock, err, keep, &root, &NO_INDEX, decide)?
			.ok_or_else(listen::refused),
	}
}

pub(crate) fn unpacked(cache: &Path) -> miette::Result<Option<Listen>> {
	listen::find(&root(cache)?)
}

pub(crate) fn discard(err: &mut dyn Write, listen: &Listen, keep: bool) -> miette::Result<()> {
	listen::discard(err, listen, keep)
}

pub(crate) fn repairable(
	run: &dyn Run,
	cache: &Path,
	baseline: &str,
) -> miette::Result<Option<String>> {
	let root = root(cache)?;

	let Some(dump) = listen::newer_than(run, baseline)? else {
		return Ok(None);
	};

	if listen::declined(&root).as_deref() == Some(dump.as_str()) {
		return Ok(None);
	}

	Ok(Some(dump))
}

pub(crate) fn repair(
	run: &dyn Run,
	clock: &dyn Clock,
	err: &mut dyn Write,
	keep: bool,
	cache: &Path,
	dump: &str,
	decide: &dyn Decide,
) -> miette::Result<Option<Listen>> {
	let root = root(cache)?;
	let taken = listen::fetch_named(
		run,
		clock,
		err,
		keep,
		&Download {
			dump,
			offer: &HOLED,
			root: &root,
		},
		decide,
	)?;

	if taken.is_none() {
		listen::decline(&root, dump)?;
	}

	Ok(taken)
}
