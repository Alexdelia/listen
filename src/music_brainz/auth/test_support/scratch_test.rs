use std::fs;

use crate::music_brainz::auth::test_support::Scratch;

#[test]
fn a_scratch_dir_exists_while_it_is_held_and_is_gone_once_dropped() {
	let scratch = Scratch::new("scratch_lifetime");
	let path = scratch.path().to_path_buf();

	assert!(path.is_dir());

	drop(scratch);

	assert!(!path.exists());
}

#[test]
fn a_scratch_dir_starts_empty_even_when_a_run_left_it_behind() {
	let left = Scratch::new("scratch_left_behind");
	fs::write(left.path().join("left"), "left").expect("a file is written");

	let scratch = Scratch::new("scratch_left_behind");

	assert!(!scratch.path().join("left").exists());
}
