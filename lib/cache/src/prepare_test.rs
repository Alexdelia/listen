use std::{fs, path::Path};

use crate::{prepare, test_support::scratch_dir::ScratchDir};

#[test]
fn prepare_creates_every_missing_parent() {
	let scratch = ScratchDir::new("prepare_parent");
	let file = scratch.path().join("a").join("b").join("file");

	prepare(&file).expect("parents are created");

	assert!(scratch.path().join("a").join("b").is_dir());
	assert!(!file.exists());
}

#[test]
fn prepare_accepts_a_path_without_a_parent() {
	prepare(Path::new("/")).expect("nothing to create");
}

#[test]
fn prepare_accepts_a_bare_file_name() {
	prepare(Path::new("bare")).expect("the current directory exists");
}

#[test]
fn prepare_cannot_create_a_parent_below_a_file() {
	let scratch = ScratchDir::new("prepare_below_file");
	let blocker = scratch.path().join("blocker");
	fs::write(&blocker, "").expect("a file");

	let error = prepare(&blocker.join("child").join("file")).expect_err("a file has no children");

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", blocker.join("child").display())
	);
}
