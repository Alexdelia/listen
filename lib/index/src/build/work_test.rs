use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::{
	build::work::{DIR, exclude, open},
	index::layout::{USER_LISTEN, USER_STAT},
	test_support::{locked::Locked, scratch},
	work::{ARTIST, LIBRARY, STAT},
};

fn shard(under: &Path, name: &str) -> PathBuf {
	let shard = under.join(name).join("0.parquet");
	fs::create_dir_all(under.join(name)).unwrap();
	fs::write(&shard, b"partial").unwrap();

	shard
}

fn partial(work: &Path) -> PathBuf {
	shard(work, LIBRARY)
}

fn stat(dir: &Path) -> PathBuf {
	let stat = dir.join(USER_STAT);
	fs::write(&stat, b"built").unwrap();

	stat
}

#[test]
fn the_same_dump_keeps_what_a_previous_run_already_scanned() {
	let dir = scratch::of("work", "resume");
	let work = open(&dir, "20260712-000004").unwrap();
	let partial = partial(&work);

	let again = open(&dir, "20260712-000004").unwrap();

	assert_eq!(again, work);
	assert!(partial.exists());
}

#[test]
fn another_dump_throws_the_previous_scan_away() {
	let dir = scratch::of("work", "stale");
	let work = open(&dir, "20260712-000004").unwrap();
	let partial = partial(&work);

	drop(open(&dir, "20260809-000003").unwrap());

	assert!(!partial.exists());
}

#[test]
fn a_work_directory_left_by_an_older_version_is_thrown_away() {
	let dir = scratch::of("work", "unstamped");
	let work = dir.join(DIR);
	let partial = partial(&work);

	drop(open(&dir, "20260712-000004").unwrap());

	assert!(!partial.exists());
}

#[test]
fn the_declaration_never_reaches_the_scan_so_editing_it_throws_nothing_away() {
	let dir = scratch::of("work", "declaration");
	let work = open(&dir, "20260712-000004").unwrap();
	let partial = partial(&work);
	let artist = shard(&work, ARTIST);
	let listen = shard(&dir, USER_LISTEN);
	let stat = stat(&dir);

	drop(open(&dir, "20260712-000004").unwrap());

	assert!(partial.exists());
	assert!(artist.exists());
	assert!(listen.exists());
	assert!(stat.exists());
}

#[test]
fn resuming_under_the_same_own_listener_keeps_what_was_pooled_for_it() {
	let dir = scratch::of("work", "same_own");
	let work = open(&dir, "20260712-000004").unwrap();
	exclude(&work, 1).unwrap();
	let stat = shard(&work, STAT);
	let listen = shard(&work, USER_LISTEN);

	exclude(&work, 1).unwrap();

	assert!(stat.exists());
	assert!(listen.exists());
}

#[test]
fn another_own_listener_throws_away_what_the_previous_one_pooled() {
	let dir = scratch::of("work", "other_own");
	let work = open(&dir, "20260712-000004").unwrap();
	let partial = partial(&work);
	exclude(&work, 1).unwrap();
	let stat = shard(&work, STAT);
	let listen = shard(&work, USER_LISTEN);

	exclude(&work, 2).unwrap();

	assert!(!stat.exists());
	assert!(!listen.exists());
	assert!(partial.exists());
}

#[test]
fn another_dump_leaves_the_published_index_alone() {
	let dir = scratch::of("work", "published");
	drop(open(&dir, "20260712-000004").unwrap());
	let listen = shard(&dir, USER_LISTEN);
	let stat = stat(&dir);

	drop(open(&dir, "20260809-000003").unwrap());

	assert!(listen.exists());
	assert!(stat.exists());
}

#[test]
fn a_pooled_part_that_cannot_be_removed_stops_the_own_listener_from_being_swapped() {
	let dir = scratch::of("work", "unremovable");
	let work = open(&dir, "20260712-000004").unwrap();
	exclude(&work, 1).unwrap();
	let stat = shard(&work, STAT);
	let locked = Locked::new(stat.parent().unwrap());

	let failure = exclude(&work, 2).unwrap_err();

	drop(locked);
	assert!(
		format!("{failure:?}").contains("cannot remove"),
		"{failure:?}"
	);
	assert!(stat.exists());
}
