use std::{io::Write, path::Path, sync::Mutex};

use super::{
	super::{
		super::board::Running,
		Mirror,
		incremental::{self, Incremental, Pending},
	},
	pipe::piped,
	shared::Shared,
};

pub(super) const IN_HAND: u64 = 2;
const UNPACKING: u64 = 2;

pub(crate) const AT_ONCE: u64 = IN_HAND + UNPACKING;

pub(crate) struct Bar<'bar> {
	pub downloading: &'bar Running,
	pub folding: &'bar Running,
	pub unpacking: &'bar Running,
	pub verifying: &'bar Running,
}

pub(crate) fn each(
	mirror: &Mirror<'_>,
	err: &mut (dyn Write + Send),
	keep: bool,
	root: &Path,
	pending: &[&Pending],
	bar: &Bar<'_>,
	fold: &mut dyn FnMut(&Incremental) -> miette::Result<()>,
) -> miette::Result<()> {
	let writer = &Mutex::new(err);

	piped(
		pending,
		&move |waiting| {
			incremental::pull(
				mirror,
				&mut Shared::new(writer),
				keep,
				root,
				waiting,
				bar.downloading,
				bar.verifying,
			)
		},
		&mut move |waiting| one(&mut Shared::new(writer), keep, root, waiting, bar, fold),
	)
}

fn one(
	err: &mut dyn Write,
	keep: bool,
	root: &Path,
	pending: &Pending,
	bar: &Bar<'_>,
	fold: &mut dyn FnMut(&Incremental) -> miette::Result<()>,
) -> miette::Result<()> {
	let incremental = incremental::opened(err, keep, root, pending, bar.unpacking)?;

	let folded = fold(&incremental);
	bar.folding.inc(1);

	incremental::release(err, keep, &incremental)?;

	folded
}
