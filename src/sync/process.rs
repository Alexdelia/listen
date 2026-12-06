use std::{collections::HashMap, path::PathBuf, sync::Arc, thread};

use async_std::{channel::Sender, task::block_on};

use crate::{
	declaration::{Quality, Source},
	music_brainz,
};

use super::{
	channel::{self, Action, Status},
	fetch,
	fetch_crew::FetchCrew,
	filter::{GroupedEntry, LibraryDir, SyncEntry},
	gain, playlist, rate, remove,
};

struct Added {
	add: Vec<Source>,
	named: HashMap<String, SyncEntry>,
	quality: HashMap<Quality, SyncEntry>,
	ungained: Option<Vec<PathBuf>>,
}

pub(super) fn process(
	fetch_crew: FetchCrew,
	sync: GroupedEntry<SyncEntry>,
	ungained: Option<Vec<PathBuf>>,
	rating: Option<(String, rate::Pending)>,
	sender: Sender<Status>,
) {
	if let Some((bearer, pending)) = rating {
		detach(&sender, |tx| block_on(rate::sync(bearer, pending, tx)));
	}

	let GroupedEntry {
		fs,
		playlist,
		quality,
	} = sync;
	let SyncEntry { add, remove } = fs;
	let recording_dir = fetch_crew.fetching.recording_dir.clone();
	let added = Added {
		add,
		named: playlist,
		quality,
		ungained,
	};

	detach(&sender, move |tx| fetched(fetch_crew, added, tx));
	detach(&sender, move |tx| {
		block_on(remove::remove(&recording_dir, &remove, tx));
	});

	drop(sender);
}

fn fetched(fetch_crew: FetchCrew, added: Added, tx: Sender<Status>) {
	let FetchCrew {
		agent,
		endpoint,
		fetching,
		limiter,
		playlist_dir,
	} = fetch_crew;
	let recording_dir = fetching.recording_dir.clone();
	let run = Arc::clone(&fetching.run);

	thread::scope(|scope| {
		drop(scope.spawn(|| {
			gain::each(run.as_ref(), added.ungained.unwrap_or_default(), |status| {
				block_on(channel::report(&tx, Action::AddGain, status));
			});
		}));
		block_on(fetch::fetch(
			&added.add,
			&music_brainz::client(&endpoint, &agent, &limiter),
			Arc::new(fetching),
			tx.clone(),
		));
	});
	block_on(playlist::all(
		&LibraryDir {
			playlist: &playlist_dir,
			recording: &recording_dir,
		},
		added.quality,
		added.named,
		tx,
	));
}

fn detach(sender: &Sender<Status>, work: impl FnOnce(Sender<Status>) + Send + 'static) {
	let tx = sender.clone();

	drop(thread::spawn(move || work(tx)));
}
