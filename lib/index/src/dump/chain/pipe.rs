use std::{
	sync::mpsc::{self, Receiver},
	thread,
};

use super::super::super::parallel;

pub(super) const AHEAD: usize = 1;

pub(super) fn piped<T>(
	item_list: &[T],
	produce: &(dyn Fn(&T) -> miette::Result<()> + Sync),
	consume: &mut dyn FnMut(&T) -> miette::Result<()>,
) -> miette::Result<()>
where
	T: Sync,
{
	let (send, receive) = mpsc::sync_channel(AHEAD);

	thread::scope(|scope| {
		let producing = scope.spawn(move || {
			for item in item_list {
				produce(item)?;

				if send.send(item).is_err() {
					break;
				}
			}

			Ok(())
		});

		let consumed = consume_each(&receive, consume);
		drop(receive);
		consumed?;

		parallel::joined(producing.join())
	})
}

fn consume_each<T>(
	receive: &Receiver<&T>,
	consume: &mut dyn FnMut(&T) -> miette::Result<()>,
) -> miette::Result<()> {
	while let Ok(item) = receive.recv() {
		consume(item)?;
	}

	Ok(())
}
