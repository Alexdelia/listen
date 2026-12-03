use std::{fs, path::Path};

use crate::{
	index::{
		layout::{
			ARTIST_LINK, BUCKET, META, RECORDING, RECORDING_ARTIST, RECORDING_LISTENER,
			USER_LISTEN, USER_STAT, shard,
		},
		meta::forget,
		state::{built, indexed, predates_listener, predates_stat, readable},
	},
	test_support::scratch,
};

const HALF: u32 = BUCKET.div_euclid(2);

fn lay_out(dir: &Path, count: u32) {
	let into = dir.join(USER_LISTEN);
	fs::create_dir_all(&into).unwrap();

	for part in [
		RECORDING,
		RECORDING_ARTIST,
		RECORDING_LISTENER,
		USER_STAT,
		META,
	] {
		fs::write(dir.join(part), b"built").unwrap();
	}
	for bucket in 0..count {
		fs::write(into.join(shard(bucket)), b"built").unwrap();
	}
}

#[test]
fn every_bucket_alongside_the_written_meta_is_an_index() {
	let dir = scratch::of("index", "whole");
	lay_out(&dir, BUCKET);

	assert!(indexed(&dir));
	assert!(!predates_stat(&dir));
	assert!(!predates_listener(&dir));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_index_written_before_the_listener_stat_is_one_to_recover() {
	let dir = scratch::of("index", "predate");
	lay_out(&dir, BUCKET);
	fs::remove_file(dir.join(USER_STAT)).unwrap();

	assert!(!indexed(&dir));
	assert!(predates_stat(&dir));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_index_written_before_the_listener_count_still_counts_as_one() {
	let dir = scratch::of("index", "uncounted");
	lay_out(&dir, BUCKET);
	fs::remove_file(dir.join(RECORDING_LISTENER)).unwrap();

	assert!(indexed(&dir));
	assert!(predates_listener(&dir));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_stat_cannot_be_recovered_from_listens_that_are_not_all_there() {
	let dir = scratch::of("index", "half");
	lay_out(&dir, HALF);
	fs::remove_file(dir.join(USER_STAT)).unwrap();

	assert!(!predates_stat(&dir));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_build_interrupted_partway_through_the_buckets_is_not_an_index() {
	let dir = scratch::of("index", "interrupted");
	lay_out(&dir, HALF);

	assert!(!indexed(&dir));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_index_whose_meta_is_forgotten_is_built_again() {
	let dir = scratch::of("index", "forgotten");
	lay_out(&dir, BUCKET);

	forget(&dir).unwrap();

	assert!(!dir.join(META).exists());
	assert!(!indexed(&dir));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn forgetting_a_meta_that_was_never_written_is_not_an_error() {
	let dir = scratch::of("index", "never");

	forget(&dir).unwrap();
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_index_without_its_artist_link_is_not_built_yet() {
	let dir = scratch::of("index", "link");
	lay_out(&dir, BUCKET);

	assert!(!built(&dir));

	fs::write(dir.join(ARTIST_LINK), b"built").unwrap();

	assert!(built(&dir));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_index_with_every_part_is_readable_as_it_stands() {
	let dir = scratch::of("index", "readable");
	lay_out(&dir, BUCKET);
	fs::write(dir.join(ARTIST_LINK), b"built").unwrap();

	assert!(readable(&dir));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_index_missing_its_listener_count_is_not_readable_as_it_stands() {
	let dir = scratch::of("index", "unreadable_listener");
	lay_out(&dir, BUCKET);
	fs::write(dir.join(ARTIST_LINK), b"built").unwrap();
	fs::remove_file(dir.join(RECORDING_LISTENER)).unwrap();

	assert!(!readable(&dir));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_index_missing_its_artist_links_is_not_readable_as_it_stands() {
	let dir = scratch::of("index", "unreadable_link");
	lay_out(&dir, BUCKET);

	assert!(!readable(&dir));
	fs::remove_dir_all(&dir).unwrap();
}
