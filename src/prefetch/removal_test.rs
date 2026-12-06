use std::fs;

use uuid::Uuid;

use crate::prefetch::{removal::remove_if_present, test_support::scratch};

#[test]
fn removing_what_is_already_gone_is_no_error() {
	let prefetch = scratch("removal_gone");

	remove_if_present(&prefetch.complete(Uuid::nil())).unwrap();
}

#[test]
fn a_file_present_is_removed() {
	let prefetch = scratch("removal_present");
	let complete = prefetch.complete(Uuid::nil());
	listen_cache::prepare(&complete).unwrap();
	fs::write(&complete, b"mp3").unwrap();

	remove_if_present(&complete).unwrap();

	assert!(!complete.exists());
	drop(fs::remove_dir_all(&prefetch.dir));
}

#[test]
fn what_cannot_be_removed_is_an_error_naming_it() {
	let prefetch = scratch("removal_stuck");
	let complete = prefetch.complete(Uuid::nil());
	fs::create_dir_all(complete.join("stuck")).unwrap();

	let error = remove_if_present(&complete).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot remove {}", complete.display())
	);
	drop(fs::remove_dir_all(&prefetch.dir));
}
