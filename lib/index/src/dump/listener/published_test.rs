use listen_process::test_support::Script;

use crate::{
	dump::rsync,
	test_support::reply::{failed, printed},
};

use super::{
	published::{Published, latest, published_of, unread},
	test_support::{ARCHIVE, DIR, REACH},
};

const OVER: &str = "http://listens.test";

fn nothing_special(reach: u64) -> Published {
	Published {
		url: String::new(),
		size: 0,
		reach,
	}
}

#[test]
fn a_dump_published_past_the_one_already_read_is_read_in_turn() {
	assert!(unread(
		&nothing_special(20_260_823_000_003),
		Some(20_260_822_000_003)
	));
}

#[test]
fn a_dump_no_newer_than_the_one_already_read_is_left_alone() {
	assert!(!unread(
		&nothing_special(20_260_822_000_003),
		Some(20_260_822_000_003)
	));
}

#[test]
fn every_dump_is_worth_reading_when_none_was_read_before() {
	assert!(unread(&nothing_special(20_260_822_000_003), None));
}

#[test]
fn only_the_listens_of_the_dump_are_read_through() {
	let published = published_of(
		&rsync::Entry {
			name: format!("{DIR}/{ARCHIVE}"),
			size: 221_113_842,
		},
		OVER,
	)
	.unwrap();

	assert_eq!(published.reach, REACH);
	assert_eq!(published.size, 221_113_842);
	assert_eq!(
		published.url,
		format!("{OVER}/listenbrainz/incremental/{DIR}/{ARCHIVE}")
	);
}

#[test]
fn an_entry_outside_a_dump_directory_is_not_published() {
	let entry = rsync::Entry {
		name: "LATEST".to_owned(),
		size: 1,
	};

	assert!(published_of(&entry, OVER).is_none());
}

#[test]
fn a_directory_not_named_after_a_dump_is_not_published() {
	let entry = rsync::Entry {
		name: format!("somewhere/{ARCHIVE}"),
		size: 1,
	};

	assert!(published_of(&entry, OVER).is_none());
}

#[test]
fn only_the_latest_dump_published_is_listed() {
	let script = Script::new(vec![printed(&format!(
		"-rw-r--r-- 1 2026/08/22 00:00:03 listenbrainz-dump-2636-20260822-000003-incremental/listenbrainz-listens-dump-2636-20260822-000003-incremental.tar.zst\n\
		-rw-r--r-- 2 2026/08/23 00:00:03 {DIR}/{ARCHIVE}\n\
		-rw-r--r-- 3 2026/08/21 00:00:03 listenbrainz-dump-2635-20260821-000003-incremental/listenbrainz-listens-dump-2635-20260821-000003-incremental.tar.zst\n"
	))]);

	let latest = latest(&script, OVER).unwrap();

	assert_eq!(latest.len(), 1);
	assert_eq!(latest[0].reach, REACH);
	assert_eq!(latest[0].size, 2);
	assert_eq!(
		script.calls().remove(0).argument_slice(),
		[
			"--list-only",
			"--recursive",
			"--include=*/",
			"--include=listenbrainz-listens-dump-*-incremental.tar.zst",
			"--exclude=*",
			"rsync://data.metabrainz.org/musicbrainz/listenbrainz/incremental/"
		]
	);
}

#[test]
fn nothing_published_lists_nothing() {
	let script = Script::new(vec![printed("")]);

	assert!(latest(&script, OVER).unwrap().is_empty());
}

#[test]
fn a_listing_rsync_refuses_is_an_error() {
	let script = Script::new(vec![failed(23, "no such module\n")]);

	let error = latest(&script, OVER).err().unwrap();

	assert!(
		error.to_string().starts_with("rsync could not list "),
		"{error}"
	);
}
