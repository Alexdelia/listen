use std::{fs, path::PathBuf};

use crate::{
	declaration::{Entry, Quality, Source},
	library::recording::path_in,
	sync::{
		filter::{Filtered, LibraryDir, sync},
		test_support::source,
	},
	test_support::Scratch,
};

struct Disk {
	scratch: Scratch,
}

impl Disk {
	fn filtered(&self, list: Vec<Entry>) -> miette::Result<Filtered> {
		sync(
			&LibraryDir {
				playlist: &self.playlist(),
				recording: &self.recording(),
			},
			list,
		)
	}

	fn new(name: &str) -> Self {
		let disk = Self {
			scratch: Scratch::new(name),
		};
		fs::create_dir_all(disk.recording()).expect("the recording dir is created");
		fs::create_dir_all(disk.playlist()).expect("the playlist dir is created");

		disk
	}

	fn plant_playlist(&self, stem: &str, content: &[u8]) {
		fs::write(self.playlist().join(stem).with_extension("m3u"), content)
			.expect("a playlist is planted");
	}

	fn plant_recording(&self, planted: Source) {
		fs::write(path_in(&self.recording(), planted), b"mp3").expect("a recording is planted");
	}

	fn playlist(&self) -> PathBuf {
		self.scratch.path().join("playlist")
	}

	fn recording(&self) -> PathBuf {
		self.scratch.path().join("recording")
	}
}

fn declared(recording: Source, quality: Quality, playlist: &[&str]) -> Entry {
	Entry {
		source: recording,
		quality,
		playlist: playlist.iter().map(|name| (*name).to_owned()).collect(),
	}
}

fn line_list(source_list: &[Source]) -> Vec<u8> {
	let line = source_list
		.iter()
		.map(|listed| format!("../recording/{listed}.mp3\n"))
		.collect::<Vec<_>>()
		.concat();

	format!("#EXTM3U\n{line}").into_bytes()
}

#[test]
fn a_declared_recording_on_disk_is_kept() {
	let disk = Disk::new("filter_kept");
	disk.plant_recording(source(1));

	let filtered = disk
		.filtered(vec![declared(source(1), 0, &[])])
		.expect("filtered");

	assert_eq!(filtered.kept, [source(1)]);
	assert!(!filtered.entry.fs.changed());
}

#[test]
fn a_declared_recording_missing_is_added() {
	let disk = Disk::new("filter_added");

	let filtered = disk
		.filtered(vec![declared(source(1), 0, &[])])
		.expect("filtered");

	assert_eq!(filtered.entry.fs.add, [source(1)]);
	assert_eq!(filtered.kept, Vec::<Source>::new());
}

#[test]
fn a_file_not_declared_is_removed() {
	let disk = Disk::new("filter_removed");
	disk.plant_recording(source(2));

	let filtered = disk.filtered(Vec::new()).expect("filtered");

	assert_eq!(filtered.entry.fs.remove, [source(2)]);
}

#[test]
fn q_playlists_hold_every_q_up_to_the_entry() {
	let disk = Disk::new("filter_q");

	let filtered = disk
		.filtered(vec![declared(source(1), 2, &[])])
		.expect("filtered");

	let mut quality_list = filtered.entry.quality.keys().copied().collect::<Vec<_>>();
	quality_list.sort_unstable();
	assert_eq!(quality_list, [0, 1, 2]);
	assert!(
		filtered
			.entry
			.quality
			.values()
			.all(|update| update.add == [source(1)])
	);
}

#[test]
fn a_named_playlist_line_not_declared_is_removed() {
	let disk = Disk::new("filter_playlist");
	disk.plant_playlist("a", &line_list(&[source(2)]));

	let filtered = disk
		.filtered(vec![declared(source(1), 0, &["a"])])
		.expect("filtered");

	let update = &filtered.entry.playlist["a"];
	assert_eq!(update.add, [source(1)]);
	assert_eq!(update.remove, [source(2)]);
}

#[test]
fn a_q_playlist_line_not_declared_is_removed() {
	let disk = Disk::new("filter_q_removed");
	disk.plant_playlist("+q3", &line_list(&[source(2)]));

	let filtered = disk.filtered(Vec::new()).expect("filtered");

	assert_eq!(filtered.entry.quality[&3].remove, [source(2)]);
}

#[test]
fn unchanged_playlists_are_left_out() {
	let disk = Disk::new("filter_unchanged");
	disk.plant_recording(source(1));
	disk.plant_playlist("+q0", &line_list(&[source(1)]));
	disk.plant_playlist("a", &line_list(&[source(1)]));

	let filtered = disk
		.filtered(vec![declared(source(1), 0, &["a"])])
		.expect("filtered");

	assert!(filtered.entry.quality.is_empty());
	assert!(filtered.entry.playlist.is_empty());
}

#[test]
fn entries_come_back_sorted() {
	let disk = Disk::new("filter_sorted");
	disk.plant_recording(source(9));
	disk.plant_recording(source(8));
	disk.plant_playlist("a", &line_list(&[source(7), source(6)]));

	let filtered = disk
		.filtered(vec![
			declared(source(3), 0, &["a"]),
			declared(source(1), 0, &["a"]),
			declared(source(2), 0, &["a"]),
		])
		.expect("filtered");

	assert_eq!(filtered.entry.fs.add, [source(1), source(2), source(3)]);
	assert_eq!(filtered.entry.fs.remove, [source(8), source(9)]);
	assert_eq!(
		filtered.entry.quality[&0].add,
		[source(1), source(2), source(3)]
	);
	assert_eq!(
		filtered.entry.playlist["a"].add,
		[source(1), source(2), source(3)]
	);
	assert_eq!(filtered.entry.playlist["a"].remove, [source(6), source(7)]);
}

#[test]
fn missing_dirs_are_created() {
	let scratch = Scratch::new("filter_created");
	let recording = scratch.path().join("output/recording");
	let playlist = scratch.path().join("output/playlist");

	let filtered = sync(
		&LibraryDir {
			playlist: &playlist,
			recording: &recording,
		},
		Vec::new(),
	)
	.expect("filtered");

	assert_eq!(filtered.kept, Vec::<Source>::new());
	assert!(recording.is_dir());
	assert!(playlist.is_dir());
}

fn blocked(scratch: &Scratch) -> PathBuf {
	let file = scratch.path().join("file");
	fs::write(&file, b"").expect("a file is planted");

	file.join("dir")
}

#[test]
fn a_recording_dir_that_cannot_be_created_is_an_error() {
	let scratch = Scratch::new("filter_recording_blocked");
	let recording = blocked(&scratch);

	let error = sync(
		&LibraryDir {
			playlist: &scratch.path().join("playlist"),
			recording: &recording,
		},
		Vec::new(),
	)
	.err()
	.expect("a dir under a file cannot be created");

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", recording.display())
	);
}

#[test]
fn a_playlist_dir_that_cannot_be_created_is_an_error() {
	let scratch = Scratch::new("filter_playlist_blocked");
	let playlist = blocked(&scratch);

	let error = sync(
		&LibraryDir {
			playlist: &playlist,
			recording: &scratch.path().join("recording"),
		},
		Vec::new(),
	)
	.err()
	.expect("a dir under a file cannot be created");

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", playlist.display())
	);
}

#[test]
fn a_q_playlist_named_without_a_q_is_an_error() {
	let disk = Disk::new("filter_bad_q");
	disk.plant_playlist("+qx", b"");

	assert!(disk.filtered(Vec::new()).is_err());
}

#[test]
fn a_playlist_that_is_not_text_is_an_error() {
	let disk = Disk::new("filter_not_text");
	disk.plant_playlist("a", &[0xff, 0xfe]);

	let error = disk
		.filtered(Vec::new())
		.err()
		.expect("a playlist that is not text cannot be read");

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", disk.playlist().join("a.m3u").display())
	);
}
