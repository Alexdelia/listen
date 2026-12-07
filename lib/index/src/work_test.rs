use std::{fs, path::Path};

use console::strip_ansi_codes;

use crate::{
	index::{
		Meta,
		layout::{META, RECORDING, RECORDING_ARTIST, RECORDING_LISTENER, USER_LISTEN, USER_STAT},
	},
	test_support::{locked::Locked, scratch},
	work::{ARTIST, LIBRARY, STAT, opened, publish, published, release, stamp},
};

fn staged(work: &Path) {
	for part in [RECORDING, RECORDING_ARTIST, RECORDING_LISTENER, USER_STAT] {
		fs::write(work.join(part), b"fresh").unwrap();
	}

	let listen = work.join(USER_LISTEN);
	fs::create_dir_all(&listen).unwrap();
	fs::write(listen.join("0.parquet"), b"fresh").unwrap();
}

fn meta() -> Meta {
	Meta {
		built: "2026-08-15".to_owned(),
		dump: "20260712-000004".to_owned(),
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

fn said(out: &[u8]) -> String {
	strip_ansi_codes(&String::from_utf8_lossy(out)).into_owned()
}

#[test]
fn a_staged_part_is_named_what_an_earlier_run_wrote_on_disk() {
	assert_eq!(LIBRARY, "library");
	assert_eq!(ARTIST, "artist");
	assert_eq!(STAT, "stat");
}

#[test]
fn publishing_puts_every_staged_part_in_place() {
	let dir = scratch::of("index_work", "publish");
	let held = dir.join(USER_STAT);
	fs::write(&held, b"held").unwrap();
	let work = opened(&dir, "staging", "stamp", "one").unwrap();
	staged(&work);

	publish(&work, &dir, &meta()).unwrap();

	assert_eq!(fs::read(&held).unwrap(), b"fresh");
	for part in published() {
		assert!(dir.join(part).exists(), "{part}");
		assert!(!work.join(part).exists(), "{part}");
	}
	assert!(dir.join(META).exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_publish_that_cannot_finish_leaves_no_meta_vouching_for_a_half_swapped_index() {
	let dir = scratch::of("index_work", "torn");
	fs::write(dir.join(META), b"{}").unwrap();
	let work = opened(&dir, "staging", "stamp", "one").unwrap();

	let failed = publish(&work, &dir, &meta()).unwrap_err();

	assert_eq!(
		failed.to_string(),
		format!("cannot move into {}", dir.join(RECORDING).display())
	);

	assert!(!dir.join(META).exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_publish_that_cannot_forget_the_meta_says_which() {
	let dir = scratch::of("index_work", "forget");
	fs::write(dir.join(META), b"{}").unwrap();

	let locked = Locked::new(&dir);
	let failed = publish(&dir.join("staging"), &dir, &meta()).unwrap_err();
	drop(locked);

	assert_eq!(
		failed.to_string(),
		format!("cannot remove {}", dir.join(META).display())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_publish_that_cannot_clear_a_published_part_says_which() {
	let dir = scratch::of("index_work", "clear");
	fs::write(dir.join(RECORDING), b"held").unwrap();

	let locked = Locked::new(&dir);
	let failed = publish(&dir.join("staging"), &dir, &meta()).unwrap_err();
	drop(locked);

	assert_eq!(
		failed.to_string(),
		format!("cannot remove {}", dir.join(RECORDING).display())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_same_stamp_keeps_what_a_previous_run_left() {
	let dir = scratch::of("index_work", "resume");
	let work = opened(&dir, "staging", "stamp", "one").unwrap();
	let left = work.join("left");
	fs::write(&left, b"partial").unwrap();

	let again = opened(&dir, "staging", "stamp", "one").unwrap();

	assert_eq!(again, work);
	assert!(left.exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn another_stamp_throws_away_what_a_previous_run_left() {
	let dir = scratch::of("index_work", "stale");
	let work = opened(&dir, "staging", "stamp", "one").unwrap();
	let left = work.join("left");
	fs::write(&left, b"partial").unwrap();

	let reopened = opened(&dir, "staging", "stamp", "two").unwrap();

	assert_eq!(reopened, work);
	assert!(!left.exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_work_directory_of_another_stamp_that_cannot_be_cleared_says_which() {
	let dir = scratch::of("index_work", "uncleared");
	let work = opened(&dir, "staging", "stamp", "one").unwrap();

	let locked = Locked::new(&dir);
	let failed = opened(&dir, "staging", "stamp", "two").unwrap_err();
	drop(locked);

	assert_eq!(
		failed.to_string(),
		format!("cannot remove {}", work.display())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_stamp_that_cannot_be_written_in_a_fresh_work_directory_says_where() {
	let dir = scratch::of("index_work", "unwritable");

	let failed = opened(&dir, "staging", "nested/stamp", "one").unwrap_err();

	assert_eq!(
		failed.to_string(),
		format!(
			"cannot write {}",
			dir.join("staging").join("nested/stamp").display()
		)
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_work_directory_that_cannot_be_created_says_where() {
	let dir = scratch::of("index_work", "blocked");
	let file = dir.join("file");
	fs::write(&file, b"in the way").unwrap();

	let failed = opened(&file, "staging", "stamp", "one").unwrap_err();

	assert_eq!(
		failed.to_string(),
		format!("cannot create {}", file.join("staging").display())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_stamp_that_cannot_be_written_says_where() {
	let dir = scratch::of("index_work", "unstamped");
	let work = dir.join("absent");

	let failed = stamp(&work, "stamp", "one").unwrap_err();

	assert_eq!(
		failed.to_string(),
		format!("cannot write {}", work.join("stamp").display())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn releasing_leaves_nothing_behind() {
	let dir = scratch::of("index_work", "release");
	let work = opened(&dir, "staging", "stamp", "one").unwrap();
	let mut out = Vec::new();

	release(&mut out, &work, false).unwrap();

	assert!(!work.exists());
	assert_eq!(out, b"");
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_release_the_environment_forbids_keeps_the_work_directory() {
	let dir = scratch::of("index_work", "kept");
	let work = opened(&dir, "staging", "stamp", "one").unwrap();
	let mut out = Vec::new();

	release(&mut out, &work, true).unwrap();

	assert!(work.exists());
	assert_eq!(
		said(&out),
		format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
			work.display()
		)
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_work_directory_that_cannot_be_released_is_said_to_be_kept() {
	let dir = scratch::of("index_work", "stuck");
	let work = opened(&dir, "staging", "stamp", "one").unwrap();
	let mut out = Vec::new();

	let locked = Locked::new(&dir);
	release(&mut out, &work, false).unwrap();
	drop(locked);

	assert!(work.exists());
	assert_eq!(
		said(&out),
		format!("work directory kept at {}\n", work.display())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_release_that_cannot_say_where_the_work_stayed_fails() {
	let dir = scratch::of("index_work", "mute");
	let work = opened(&dir, "staging", "stamp", "one").unwrap();
	let mut full: &mut [u8] = &mut [];

	let locked = Locked::new(&dir);
	let failed = release(&mut full, &work, false).unwrap_err();
	drop(locked);

	assert_eq!(failed.to_string(), "failed to write whole buffer");
	fs::remove_dir_all(&dir).unwrap();
}
