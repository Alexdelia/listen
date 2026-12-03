use std::{fs, os::unix::fs::symlink, path::PathBuf};

use crate::test_support::{locked::Locked, refusing::Refusing, said::said, scratch};

use super::{release::discard, test_support::listen, unpacked::LISTEN};

fn dump_dir(tag: &str) -> (PathBuf, PathBuf) {
	let root = scratch::of("release", tag);
	let dir = root.join(LISTEN);
	fs::create_dir_all(&dir).unwrap();

	(root, dir)
}

#[test]
fn discarding_removes_the_dump() {
	let (_root, dir) = dump_dir("discard");
	fs::write(dir.join("0.parquet"), b"payload").unwrap();

	discard(&mut Vec::new(), &listen(dir.clone()), false).unwrap();

	assert!(!dir.exists());
}

#[test]
fn discarding_a_linked_dump_leaves_what_it_points_at_alone() {
	let (root, dir) = dump_dir("linked");
	let elsewhere = root.join("elsewhere.parquet");
	fs::write(&elsewhere, b"payload").unwrap();
	symlink(&elsewhere, dir.join("0.parquet")).unwrap();

	discard(&mut Vec::new(), &listen(dir.clone()), false).unwrap();

	assert!(!dir.exists());
	assert!(elsewhere.exists(), "the link target must survive");
}

#[test]
fn discarding_what_is_already_gone_is_not_an_error() {
	let root = scratch::of("release", "gone");
	let mut err = Vec::new();

	discard(&mut err, &listen(root.join(LISTEN)), false).unwrap();

	assert_eq!(said(&err), "");
}

#[test]
fn a_kept_dump_stays_and_the_release_is_not_announced() {
	let (_root, dir) = dump_dir("kept");
	let mut err = Vec::new();

	discard(&mut err, &listen(dir.clone()), true).unwrap();

	assert!(dir.exists());
	assert_eq!(
		said(&err),
		format!(
			"DECLARATIVE_LISTEN_KEEP is set, keeping {}\n",
			dir.display()
		)
	);
}

#[test]
fn the_release_is_announced_with_the_weight_of_the_files_it_frees() {
	let (_root, dir) = dump_dir("announced");
	fs::write(dir.join("0.parquet"), b"payload").unwrap();
	fs::write(dir.join("1.parquet"), b"more").unwrap();
	fs::create_dir_all(dir.join("nested")).unwrap();
	let mut err = Vec::new();

	discard(&mut err, &listen(dir), false).unwrap();

	assert_eq!(said(&err), "index built, releasing its 11 B dump\n");
}

#[test]
fn a_release_that_cannot_be_announced_leaves_the_dump_in_place() {
	let (_root, dir) = dump_dir("unannounced");
	let mut err = Refusing::to_say("releasing");

	let error = discard(&mut err, &listen(dir.clone()), false).unwrap_err();

	assert_eq!(error.to_string(), "refused to say releasing");
	assert!(dir.exists());
}

#[test]
fn a_dump_that_cannot_be_listed_weighs_nothing_and_cannot_be_removed() {
	let (_root, dir) = dump_dir("unreadable");
	let unreadable = Locked::unreadable(&dir);
	let mut err = Vec::new();

	let error = discard(&mut err, &listen(dir.clone()), false).unwrap_err();

	drop(unreadable);
	assert_eq!(said(&err), "index built, releasing its 0 B dump\n");
	assert_eq!(
		error.to_string(),
		format!("cannot remove {}", dir.display())
	);
}
