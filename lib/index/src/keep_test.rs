use std::{fs, path::PathBuf};

use crate::keep::{discard, request, requested};

fn file(name: &str) -> PathBuf {
	let dir = crate::test_support::scratch::of("keep", name);
	let file = dir.join("payload");
	let _ = fs::write(&file, b"payload");

	file
}

#[test]
fn what_the_environment_asks_to_keep_does_not_reach_a_test() {
	assert!(!requested());
}

#[test]
fn discarding_removes_what_it_is_given() {
	let file = file("discard");

	assert!(discard(&file).is_ok());
	assert!(!file.exists());
	let _ = fs::remove_dir_all(file.parent().unwrap_or(&file));
}

#[test]
fn a_requested_keep_leaves_what_it_is_given() {
	let file = file("requested");
	let _keep = request();

	assert!(discard(&file).is_ok());
	assert!(file.exists());
	let _ = fs::remove_dir_all(file.parent().unwrap_or(&file));
}

#[test]
fn a_keep_lasts_no_longer_than_whoever_asked_for_it() {
	{
		let _keep = request();

		assert!(requested());
	}

	assert!(!requested());
}
