use std::{
	collections::HashMap,
	fs,
	os::unix::fs::{MetadataExt as _, PermissionsExt as _},
	path::{Path, PathBuf},
};

use async_std::{channel, task::block_on};

use crate::{
	declaration::{Quality, Source},
	library::recording::path_in,
	sync::{
		filter::{LibraryDir, SyncEntry},
		playlist::all,
		test_support::{source, tagged},
	},
	test_support::Scratch,
};

struct Library {
	scratch: Scratch,
}

impl Library {
	fn line(&self, source: Source) -> String {
		path_in(
			&self.recording().canonicalize().expect("it resolves"),
			source,
		)
		.to_string_lossy()
		.into_owned()
	}

	fn new(name: &str) -> Self {
		let scratch = Scratch::new(&format!("playlist_{name}"));
		for dir in ["playlist", "recording"] {
			fs::create_dir_all(scratch.path().join(dir)).expect("the dir is created");
		}

		Self { scratch }
	}

	fn playlist(&self) -> PathBuf {
		self.scratch.path().join("playlist")
	}

	fn read(&self, name: &str) -> String {
		fs::read_to_string(self.playlist().join(name)).expect("the playlist is there")
	}

	fn recording(&self) -> PathBuf {
		self.scratch.path().join("recording")
	}

	fn synced(
		&self,
		quality: HashMap<Quality, SyncEntry>,
		named: HashMap<String, SyncEntry>,
	) -> Vec<(String, Result<(), String>)> {
		self.synced_in(&self.recording(), quality, named)
	}

	fn synced_in(
		&self,
		recording: &Path,
		quality: HashMap<Quality, SyncEntry>,
		named: HashMap<String, SyncEntry>,
	) -> Vec<(String, Result<(), String>)> {
		let playlist = self.playlist();
		let dir = LibraryDir {
			playlist: &playlist,
			recording,
		};
		let (tx, rx) = channel::unbounded();

		block_on(all(&dir, quality, named, tx));

		let mut sent = Vec::new();
		while let Ok(status) = rx.try_recv() {
			sent.push((
				format!("{:?}", status.action),
				status.status.map_err(|error| error.to_string()),
			));
		}

		sent
	}
}

fn adding(source_list: &[Source]) -> SyncEntry {
	SyncEntry {
		add: source_list.to_vec(),
		remove: Vec::new(),
	}
}

fn removing(source_list: &[Source]) -> SyncEntry {
	SyncEntry {
		add: Vec::new(),
		remove: source_list.to_vec(),
	}
}

fn named(name: &str, entry: SyncEntry) -> HashMap<String, SyncEntry> {
	HashMap::from([(name.to_owned(), entry)])
}

fn synced_ok() -> (String, Result<(), String>) {
	(String::from("SyncPlaylist"), Ok(()))
}

#[test]
fn a_new_playlist_is_written_sorted_by_artist_then_title() {
	let library = Library::new("sorted");
	tagged(&library.recording(), source(1), "B title", "Alpha");
	tagged(&library.recording(), source(2), "A title", "Beta");
	tagged(&library.recording(), source(3), "C title", "alpha");

	let sent = library.synced(
		HashMap::new(),
		named("drive", adding(&[source(2), source(1), source(3)])),
	);

	assert_eq!(sent, [synced_ok()]);
	assert_eq!(
		library.read("drive.m3u"),
		[source(1), source(3), source(2)]
			.map(|each| library.line(each))
			.join("\n")
	);
}

#[test]
fn a_q_playlist_is_named_after_its_q() {
	let library = Library::new("quality");
	tagged(&library.recording(), source(1), "title", "artist");

	let sent = library.synced(HashMap::from([(3, adding(&[source(1)]))]), HashMap::new());

	assert_eq!(sent, [synced_ok()]);
	assert_eq!(library.read("+q3.m3u"), library.line(source(1)));
}

#[test]
fn q_playlists_are_synced_first_then_named_ones_each_in_order() {
	let library = Library::new("order");
	let unreadable = [source(0), source(1), source(2), source(3)];
	for each in unreadable {
		fs::create_dir_all(path_in(&library.recording(), each)).expect("unreadable is planted");
	}
	let quality = HashMap::from([(1, adding(&[source(1)])), (0, adding(&[source(0)]))]);
	let named = HashMap::from([
		(String::from("b"), adding(&[source(3)])),
		(String::from("a"), adding(&[source(2)])),
	]);

	let sent = library.synced(quality, named);

	assert_eq!(
		sent.into_iter()
			.map(|(action, status)| {
				status.map_or_else(
					|error| error.lines().next().unwrap_or_default().to_owned(),
					|()| action,
				)
			})
			.collect::<Vec<_>>(),
		unreadable
			.map(|each| [
				format!(
					"failed to read the tag of {}",
					path_in(&library.recording(), each).display()
				),
				String::from("SyncPlaylist")
			])
			.concat()
	);
}

#[test]
fn an_emptied_playlist_is_removed() {
	let library = Library::new("emptied");
	fs::write(
		library.playlist().join("drive.m3u"),
		library.line(source(1)),
	)
	.expect("the playlist is planted");

	let sent = library.synced(HashMap::new(), named("drive", removing(&[source(1)])));

	assert_eq!(sent, [synced_ok()]);
	assert!(!library.playlist().join("drive.m3u").exists());
}

#[test]
fn an_emptied_missing_playlist_stays_missing() {
	let library = Library::new("missing");

	let sent = library.synced(HashMap::new(), named("drive", removing(&[source(1)])));

	assert_eq!(sent, [synced_ok()]);
	assert!(!library.playlist().join("drive.m3u").exists());
}

#[test]
fn an_unchanged_playlist_is_not_rewritten() {
	let library = Library::new("unchanged");
	tagged(&library.recording(), source(1), "title", "artist");
	let path = library.playlist().join("drive.m3u");
	fs::write(&path, library.line(source(1))).expect("the playlist is planted");
	let planted = fs::metadata(&path).expect("the playlist is there");

	let sent = library.synced(HashMap::new(), named("drive", adding(&[source(1)])));

	let synced = fs::metadata(&path).expect("the playlist is still there");
	assert_eq!(sent, [synced_ok()]);
	assert_eq!(
		(synced.ino(), synced.modified().expect("an mtime")),
		(planted.ino(), planted.modified().expect("an mtime"))
	);
}

#[test]
fn the_header_is_kept() {
	let library = Library::new("header");
	tagged(&library.recording(), source(1), "A", "artist");
	tagged(&library.recording(), source(2), "B", "artist");
	fs::write(
		library.playlist().join("drive.m3u"),
		format!("#EXTM3U\n#mine\n{}", library.line(source(1))),
	)
	.expect("the playlist is planted");

	let sent = library.synced(HashMap::new(), named("drive", adding(&[source(2)])));

	assert_eq!(sent, [synced_ok()]);
	assert_eq!(
		library.read("drive.m3u"),
		format!(
			"#EXTM3U\n#mine\n{}\n{}",
			library.line(source(1)),
			library.line(source(2))
		)
	);
}

#[test]
fn an_untagged_recording_sorts_last_and_is_reported() {
	let library = Library::new("untagged");
	tagged(&library.recording(), source(1), "title", "artist");
	fs::write(path_in(&library.recording(), source(2)), []).expect("untagged is planted");
	fs::create_dir_all(path_in(&library.recording(), source(0))).expect("unreadable is planted");
	let unreadable = path_in(&library.recording(), source(0));

	let sent = library.synced(
		HashMap::from([(4, adding(&[source(0), source(1)]))]),
		named("drive", adding(&[source(2), source(0), source(1)])),
	);

	assert_eq!(
		sent,
		[
			(
				String::from("ReadTag"),
				Err(format!(
					"failed to read the tag of {}\nIO: Is a directory (os error 21)",
					unreadable.display()
				))
			),
			synced_ok(),
			synced_ok(),
		]
	);
	assert_eq!(
		library.read("drive.m3u"),
		[source(1), source(0), source(2)]
			.map(|each| library.line(each))
			.join("\n")
	);
}

#[test]
fn lines_are_absolute_recording_paths() {
	let library = Library::new("absolute");
	tagged(&library.recording(), source(1), "title", "artist");
	let roundabout = library.playlist().join("..").join("recording");

	let sent = library.synced_in(
		&roundabout,
		HashMap::new(),
		named("drive", adding(&[source(1)])),
	);

	let canonical = library.recording().canonicalize().expect("it resolves");
	assert_eq!(sent, [synced_ok()]);
	assert_eq!(
		library.read("drive.m3u"),
		format!("{}/{}.mp3", canonical.display(), source(1))
	);
}

#[test]
fn a_recording_dir_that_cannot_be_resolved_fails_the_playlist() {
	let library = Library::new("unresolved");
	let nowhere = library.scratch.path().join("nowhere");

	let sent = library.synced_in(
		&nowhere,
		HashMap::new(),
		named("drive", adding(&[source(1)])),
	);

	assert_eq!(
		sent,
		[(
			String::from("SyncPlaylist"),
			Err(format!("cannot resolve {}", nowhere.display()))
		)]
	);
}

#[test]
fn a_playlist_that_cannot_be_read_fails() {
	let library = Library::new("unread");
	let path = library.playlist().join("drive.m3u");
	fs::create_dir_all(&path).expect("a dir stands in the way");

	let sent = library.synced(HashMap::new(), named("drive", adding(&[source(1)])));

	assert_eq!(
		sent,
		[(
			String::from("SyncPlaylist"),
			Err(format!("cannot read {}", path.display()))
		)]
	);
}

#[test]
fn a_playlist_that_cannot_be_written_fails() {
	let library = Library::new("unwritten");
	fs::remove_dir(library.playlist()).expect("the playlist dir is gone");
	let path = library.playlist().join("drive.m3u");

	let sent = library.synced(HashMap::new(), named("drive", adding(&[source(1)])));

	assert_eq!(
		sent,
		[(
			String::from("SyncPlaylist"),
			Err(format!("cannot write {}", path.display()))
		)]
	);
}

#[test]
fn a_playlist_that_cannot_be_removed_fails() {
	let library = Library::new("unremoved");
	let path = library.playlist().join("drive.m3u");
	fs::write(&path, library.line(source(1))).expect("the playlist is planted");
	fs::set_permissions(library.playlist(), fs::Permissions::from_mode(0o555))
		.expect("the dir is read only");

	let sent = library.synced(HashMap::new(), named("drive", removing(&[source(1)])));

	fs::set_permissions(library.playlist(), fs::Permissions::from_mode(0o755))
		.expect("the dir is writable again");
	assert_eq!(
		sent,
		[(
			String::from("SyncPlaylist"),
			Err(format!("cannot remove {}", path.display()))
		)]
	);
}
