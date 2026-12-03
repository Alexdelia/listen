use std::{io::Write, path::Path};

use indicatif::ProgressBar;

use super::{
	super::super::keep,
	dump::{Incremental, read},
	pending::Pending,
	unpack::unpack,
};

pub(in crate::dump) fn opened(
	err: &mut dyn Write,
	keep: bool,
	root: &Path,
	pending: &Pending,
	bar: &ProgressBar,
) -> miette::Result<Incremental> {
	let dir = unpack(root, pending, bar)?;
	keep::discard(err, &root.join(&pending.archive), keep)?;

	read(&dir, &pending.name, pending.number)
}

pub(in crate::dump) fn release(
	err: &mut dyn Write,
	keep: bool,
	incremental: &Incremental,
) -> miette::Result<()> {
	keep::discard(err, &incremental.dir, keep)
}
