use std::{path::PathBuf, thread};

use async_std::{channel::Sender, task::block_on};

use super::{
	channel::{self, Action, Status},
	fetch,
	filter::{GroupedEntry, SyncEntry},
	gain, playlist, rate, remove,
};

pub(super) fn process(
	sync: GroupedEntry<SyncEntry>,
	ungained: Option<Vec<PathBuf>>,
	rating: Option<(String, rate::Pending)>,
	tx: Sender<Status>,
) {
	if let Some((bearer, pending)) = rating {
		detach(&tx, |tx| block_on(rate::sync(bearer, pending, tx)));
	}

	let GroupedEntry { fs, q, playlist } = sync;
	let SyncEntry { add, remove } = fs;

	detach(&tx, move |tx| {
		let gain_ready = ungained.is_some();
		thread::scope(|scope| {
			scope.spawn(|| {
				gain::each(ungained.unwrap_or_default(), |status| {
					block_on(channel::report(&tx, Action::AddGain, status));
				});
			});
			block_on(fetch::fetch(&add, gain_ready, tx.clone()));
		});
		block_on(playlist::all(q, playlist, tx));
	});
	detach(&tx, move |tx| {
		block_on(remove::remove(&remove, tx));
	});

	drop(tx);
}

fn detach(tx: &Sender<Status>, work: impl FnOnce(Sender<Status>) + Send + 'static) {
	let tx = tx.clone();

	thread::spawn(move || work(tx));
}
