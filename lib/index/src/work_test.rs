use std::{fs, path::Path};

use crate::{
	index::{
		Meta,
		layout::{META, RECORDING, RECORDING_ARTIST, RECORDING_LISTENER, USER_LISTEN, USER_STAT},
	},
	work::{ARTIST, LIBRARY, STAT, opened, publish, published, release},
};

fn staged(work: &Path) {
	for part in [RECORDING, RECORDING_ARTIST, RECORDING_LISTENER, USER_STAT] {
		let _ = fs::write(work.join(part), b"fresh");
	}

	let listen = work.join(USER_LISTEN);
	let _ = fs::create_dir_all(&listen);
	let _ = fs::write(listen.join("0.parquet"), b"fresh");
}

fn meta() -> Meta {
	Meta {
		built: "2026-08-15".to_string(),
		dump: "20260712-000004".to_string(),
		own: Some(1),
		reached: None,
		through: None,
		gap: Vec::new(),
		absorbed: 0,
		user: 5,
		recording: 35,
		user_listen: 200,
	}
}

#[test]
fn a_staged_part_is_named_what_an_earlier_run_wrote_on_disk() {
	assert_eq!(LIBRARY, "library");
	assert_eq!(ARTIST, "artist");
	assert_eq!(STAT, "stat");
}

#[test]
fn publishing_puts_every_staged_part_in_place() {
	let dir = crate::test_support::scratch::of("index_work", "publish");
	let held = dir.join(USER_STAT);
	let _ = fs::write(&held, b"held");
	let work = opened(&dir, "staging", "stamp", "one").unwrap_or_default();
	staged(&work);

	assert!(publish(&work, &dir, &meta()).is_ok());

	assert_eq!(fs::read(&held).unwrap_or_default(), b"fresh");
	for part in published() {
		assert!(dir.join(part).exists(), "{part}");
		assert!(!work.join(part).exists(), "{part}");
	}
	assert!(dir.join(META).exists());
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_publish_that_cannot_finish_leaves_no_meta_vouching_for_a_half_swapped_index() {
	let dir = crate::test_support::scratch::of("index_work", "torn");
	let _ = fs::write(dir.join(META), b"{}");
	let work = opened(&dir, "staging", "stamp", "one").unwrap_or_default();

	assert!(publish(&work, &dir, &meta()).is_err());

	assert!(!dir.join(META).exists());
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_same_stamp_keeps_what_a_previous_run_left() {
	let dir = crate::test_support::scratch::of("index_work", "resume");
	let work = opened(&dir, "staging", "stamp", "one").unwrap_or_default();
	let left = work.join("left");
	let _ = fs::write(&left, b"partial");

	let again = opened(&dir, "staging", "stamp", "one").unwrap_or_default();

	assert_eq!(again, work);
	assert!(left.exists());
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn another_stamp_throws_away_what_a_previous_run_left() {
	let dir = crate::test_support::scratch::of("index_work", "stale");
	let work = opened(&dir, "staging", "stamp", "one").unwrap_or_default();
	let left = work.join("left");
	let _ = fs::write(&left, b"partial");

	let _ = opened(&dir, "staging", "stamp", "two");

	assert!(!left.exists());
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn releasing_leaves_nothing_behind() {
	let dir = crate::test_support::scratch::of("index_work", "release");
	let work = opened(&dir, "staging", "stamp", "one").unwrap_or_default();

	release(&work);

	assert!(!work.exists());
	let _ = fs::remove_dir_all(&dir);
}
