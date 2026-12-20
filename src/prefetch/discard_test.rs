use std::{
	fs,
	path::{Path, PathBuf},
};

use uuid::Uuid;

use crate::prefetch::test_support::scratch;

const MBID: &str = "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd";
const OTHER: &str = "0b6c2a5e-6f5f-4d0e-9d3a-3f1f2f3c4d5e";

fn planted(dir: &Path, name: &str) -> PathBuf {
	let path = dir.join(name);
	listen_cache::prepare(&path).unwrap();
	fs::write(&path, b"mp3").unwrap();
	path
}

#[test]
fn every_file_of_the_recording_is_removed_partial_ones_included() {
	let prefetch = scratch("discard");
	let partial = prefetch.dir.join("partial");
	let removed = [
		planted(&prefetch.dir, &format!("{MBID}.mp3")),
		planted(&prefetch.dir, &format!("{MBID}.url")),
		planted(&partial, &format!("{MBID}.mp3")),
		planted(&partial, &format!("{MBID}.webm.part")),
	];
	let kept = [
		planted(&prefetch.dir, &format!("{OTHER}.mp3")),
		planted(&prefetch.dir, &format!("{MBID}x.mp3")),
	];

	prefetch.discard(MBID.parse::<Uuid>().unwrap()).unwrap();

	for path in removed {
		assert!(!path.exists(), "{path:?} is removed");
	}
	for path in kept {
		assert!(path.exists(), "{path:?} is kept");
	}
}

#[test]
fn a_prefetch_dir_that_does_not_exist_is_nothing_to_discard() {
	let prefetch = scratch("discard_missing");

	prefetch.discard(MBID.parse::<Uuid>().unwrap()).unwrap();

	assert!(!prefetch.dir.exists());
}
