use std::{fs, path::PathBuf};

use listen_cache::text;
use uuid::Uuid;

use crate::{
	declaration::Source,
	prefetch::{Prefetch, test_support::scratch},
};

const URL: &str = "https://unsupported.example/track";

fn prefetched(prefetch: &Prefetch, source: Source, url: &str) -> PathBuf {
	let complete = prefetch.complete(source);
	listen_cache::prepare(&complete).unwrap();
	fs::write(&complete, b"mp3").unwrap();
	text::write(&prefetch.origin(source), url).unwrap();

	complete
}

#[test]
fn a_recording_already_prefetched_from_the_same_url_is_handed_back_without_downloading() {
	let prefetch = scratch("fetch_reuse");
	let complete = prefetched(&prefetch, Uuid::nil(), URL);

	assert_eq!(prefetch.fetch(Uuid::nil(), URL).unwrap(), complete);
	let _ = fs::remove_dir_all(&prefetch.dir);
}

#[test]
fn a_recording_prefetched_from_another_url_is_downloaded_again() {
	let prefetch = scratch("fetch_other_url");
	prefetched(&prefetch, Uuid::nil(), "https://unsupported.example/before");

	assert!(prefetch.fetch(Uuid::nil(), URL).is_err());
	let _ = fs::remove_dir_all(&prefetch.dir);
}

#[test]
fn a_recording_prefetched_without_its_url_is_downloaded_again() {
	let prefetch = scratch("fetch_no_origin");
	prefetched(&prefetch, Uuid::nil(), URL);
	fs::remove_file(prefetch.origin(Uuid::nil())).unwrap();

	assert!(prefetch.fetch(Uuid::nil(), URL).is_err());
	let _ = fs::remove_dir_all(&prefetch.dir);
}
