use std::{
	path::{Path, PathBuf},
	sync::Arc,
	thread,
};

use async_std::{channel::Sender, task::block_on};

use crate::{
	endpoint::Endpoint,
	env::{self, Var},
	library, r#match,
	meta_brainz::limiter,
	music_brainz,
};

use super::{
	channel::{self, Action, Status},
	fetch::{self, Fetching},
	filter::{GroupedEntry, LibraryDir, SyncEntry},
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

	let GroupedEntry {
		fs,
		playlist,
		quality,
	} = sync;
	let SyncEntry { add, remove } = fs;

	detach(&tx, move |tx| {
		let gain_ready = ungained.is_some();
		thread::scope(|scope| {
			scope.spawn(|| {
				gain::each(
					&listen_process::System,
					ungained.unwrap_or_default(),
					|status| {
						block_on(channel::report(&tx, Action::AddGain, status));
					},
				);
			});
			block_on(fetch::fetch(
				&add,
				&music_brainz::client(&Endpoint::real(), listen_agent::shared(), &limiter()),
				Arc::new(fetching(gain_ready)),
				tx.clone(),
			));
		});
		block_on(playlist::all(
			&LibraryDir {
				playlist: Path::new(library::playlist::DIR),
				recording: Path::new(library::recording::DIR),
			},
			quality,
			playlist,
			tx,
		));
	});
	detach(&tx, move |tx| {
		block_on(remove::remove(
			Path::new(library::recording::DIR),
			&remove,
			tx,
		));
	});

	drop(tx);
}

fn fetching(gain_ready: bool) -> Fetching {
	Fetching {
		cache_root: listen_cache::root(),
		client_id: Box::new(|| env::get(Var::SoundcloudClientId)),
		gain_ready,
		is_song: Box::new(|url| r#match::is_song(url).unwrap_or(false)),
		recording_dir: PathBuf::from(library::recording::DIR),
		run: Arc::new(listen_process::System),
	}
}

fn detach(tx: &Sender<Status>, work: impl FnOnce(Sender<Status>) + Send + 'static) {
	let tx = tx.clone();

	thread::spawn(move || work(tx));
}
