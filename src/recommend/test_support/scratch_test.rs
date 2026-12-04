use std::{env, fs, process};

use crate::recommend::test_support::Scratch;

#[test]
fn a_scratch_is_an_empty_directory_that_goes_away_with_it() {
	let scratch = Scratch::new("scratch_goes_away");
	let path = scratch.path().to_path_buf();

	assert!(path.is_dir());
	assert_eq!(fs::read_dir(&path).unwrap().count(), 0);

	drop(scratch);

	assert!(!path.exists());
}

#[test]
fn a_scratch_starts_empty_even_when_an_earlier_run_left_one_behind() {
	let left = env::temp_dir().join(format!(
		"declarative_listen_recommend_scratch_left_behind_{pid}",
		pid = process::id()
	));
	fs::create_dir_all(&left).unwrap();
	fs::write(left.join("leftover"), "x").unwrap();

	let fresh = Scratch::new("scratch_left_behind");

	assert_eq!(fresh.path(), left);
	assert!(!fresh.path().join("leftover").exists());
}
