use std::{fs, os::unix::fs::symlink, path::PathBuf};

use console::strip_ansi_codes;
use listen_cache::flag;

use crate::{
	keep::{discard, removed, requested},
	test_support::{locked::Locked, scratch},
};

fn file(name: &str) -> PathBuf {
	let file = scratch::of("keep", name).join("payload");
	fs::write(&file, b"payload").unwrap();

	file
}

fn said(out: &[u8]) -> String {
	strip_ansi_codes(&String::from_utf8_lossy(out)).into_owned()
}

#[test]
fn a_keep_is_asked_for_by_the_environment_flag_alone() {
	assert_eq!(requested(), flag::enabled("DECLARATIVE_LISTEN_KEEP"));
}

#[test]
fn discarding_removes_what_it_is_given() {
	let file = file("discard");
	let mut out = Vec::new();

	discard(&mut out, &file, false).unwrap();

	assert!(!file.exists());
	assert_eq!(out, b"");
	fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn a_requested_keep_leaves_what_it_is_given_and_says_so() {
	let file = file("requested");
	let mut out = Vec::new();

	discard(&mut out, &file, true).unwrap();

	assert!(file.exists());
	assert_eq!(
		said(&out),
		format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
			file.display()
		)
	);
	fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn a_keep_that_cannot_say_so_fails() {
	let file = file("mute");
	let mut full: &mut [u8] = &mut [];

	let failed = discard(&mut full, &file, true).unwrap_err();

	assert_eq!(failed.to_string(), "failed to write whole buffer");
	fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn discarding_what_is_not_there_is_not_an_error() {
	let dir = scratch::of("keep", "absent");

	for keep in [false, true] {
		let mut out = Vec::new();

		discard(&mut out, &dir.join("nothing"), keep).unwrap();

		assert_eq!(out, b"");
	}
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn removing_a_directory_removes_what_is_inside() {
	let dir = scratch::of("keep", "tree");
	let inside = dir.join("inside");
	fs::create_dir_all(&inside).unwrap();
	fs::write(inside.join("payload"), b"payload").unwrap();

	removed(&inside).unwrap();

	assert!(!inside.exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn removing_what_is_not_there_is_not_an_error() {
	let dir = scratch::of("keep", "nothing");

	removed(&dir.join("nothing")).unwrap();

	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn removing_a_link_to_nowhere_leaves_it_alone() {
	let dir = scratch::of("keep", "dangling");
	let link = dir.join("link");
	symlink(dir.join("nowhere"), &link).unwrap();

	removed(&link).unwrap();

	assert!(link.symlink_metadata().unwrap().is_symlink());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn what_cannot_be_removed_is_named_in_the_error() {
	let file = file("locked_file");
	let dir = file.parent().unwrap().to_path_buf();
	let inside = dir.join("inside");
	fs::create_dir_all(&inside).unwrap();

	let locked = Locked::new(&dir);
	let file_failed = removed(&file).unwrap_err();
	let dir_failed = removed(&inside).unwrap_err();
	drop(locked);

	assert_eq!(
		file_failed.to_string(),
		format!("cannot remove {}", file.display())
	);
	assert_eq!(
		dir_failed.to_string(),
		format!("cannot remove {}", inside.display())
	);
	fs::remove_dir_all(&dir).unwrap();
}
