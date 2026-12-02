use std::{
	path::Path,
	sync::mpsc::{self, Receiver},
	thread,
};

use super::{
	super::{board::Running, parallel},
	incremental::{self, Incremental, Pending},
};

pub(super) const AHEAD: usize = 1;
const IN_HAND: usize = AHEAD + 1;
const UNPACKING: usize = 2;

pub(crate) const AT_ONCE: u64 = (IN_HAND + UNPACKING) as u64;

pub(crate) struct Bar<'b> {
	pub downloading: &'b Running,
	pub verifying: &'b Running,
	pub unpacking: &'b Running,
	pub folding: &'b Running,
}

pub(crate) fn each(
	root: &Path,
	pending: &[&Pending],
	bar: &Bar<'_>,
	mut fold: impl FnMut(&Incremental) -> miette::Result<()>,
) -> miette::Result<()> {
	piped(
		pending.len(),
		|step| incremental::pull(root, pending[step], bar.downloading, bar.verifying),
		|step| one(root, pending[step], bar, &mut fold),
	)
}

fn one(
	root: &Path,
	pending: &Pending,
	bar: &Bar<'_>,
	fold: &mut impl FnMut(&Incremental) -> miette::Result<()>,
) -> miette::Result<()> {
	let incremental = incremental::opened(root, pending, bar.unpacking)?;

	let folded = fold(&incremental);
	bar.folding.inc(1);

	incremental::release(&incremental)?;

	folded
}

pub(super) fn piped(
	count: usize,
	produce: impl Fn(usize) -> miette::Result<()> + Send,
	mut consume: impl FnMut(usize) -> miette::Result<()>,
) -> miette::Result<()> {
	let (send, receive) = mpsc::sync_channel(AHEAD);

	thread::scope(|scope| {
		let producing = scope.spawn(move || {
			for step in 0..count {
				produce(step)?;

				if send.send(step).is_err() {
					break;
				}
			}

			Ok(())
		});

		let consumed = consume_each(&receive, &mut consume);
		drop(receive);

		consumed.and_then(|()| parallel::joined(producing.join()))
	})
}

fn consume_each(
	receive: &Receiver<usize>,
	consume: &mut impl FnMut(usize) -> miette::Result<()>,
) -> miette::Result<()> {
	while let Ok(step) = receive.recv() {
		consume(step)?;
	}

	Ok(())
}
