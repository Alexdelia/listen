use std::fs;

use crate::test_support::{locked::Locked, scratch};

use super::{
	find::{STAMP, find},
	unpacked::LISTEN,
};

#[test]
fn a_directory_without_parquet_is_not_a_dump() {
	let root = scratch::of("find", "empty");
	fs::create_dir_all(root.join(LISTEN)).unwrap();

	assert!(find(&root).unwrap().is_none());
}

#[test]
fn a_directory_holding_parquet_is_a_dump() {
	let root = scratch::of("find", "holding");
	let dir = root.join(LISTEN);
	fs::create_dir_all(&dir).unwrap();
	fs::write(dir.join("0.parquet"), b"").unwrap();

	assert!(find(&root).unwrap().is_some());
}

#[test]
fn the_dump_is_named_after_its_timestamp() {
	let root = scratch::of("find", "stamp");
	let dir = root.join(LISTEN);
	fs::create_dir_all(&dir).unwrap();
	fs::write(dir.join("0.parquet"), b"").unwrap();
	fs::write(dir.join(STAMP), b"  20260712-000004\n").unwrap();

	assert_eq!(
		find(&root).unwrap().map(|dump| dump.name),
		Some("20260712-000004".to_owned())
	);
}

#[test]
fn a_dump_without_a_timestamp_is_named_after_its_directory() {
	let root = scratch::of("find", "unstamped");
	let dir = root.join(LISTEN);
	fs::create_dir_all(&dir).unwrap();
	fs::write(dir.join("0.parquet"), b"").unwrap();

	assert_eq!(
		find(&root).unwrap().map(|dump| dump.name),
		Some(LISTEN.to_owned())
	);
}

#[test]
fn files_that_are_not_parquet_do_not_make_a_dump() {
	let root = scratch::of("find", "other");
	let dir = root.join(LISTEN);
	fs::create_dir_all(&dir).unwrap();
	fs::write(dir.join("notes.txt"), b"").unwrap();
	fs::write(dir.join("parquet"), b"").unwrap();

	assert!(find(&root).unwrap().is_none());
}

#[test]
fn nothing_unpacked_is_no_dump() {
	let root = scratch::of("find", "absent");

	assert!(find(&root).unwrap().is_none());
}

#[test]
fn a_file_where_the_dump_directory_belongs_is_no_dump() {
	let root = scratch::of("find", "file");
	fs::write(root.join(LISTEN), b"").unwrap();

	assert!(find(&root).unwrap().is_none());
}

#[test]
fn a_dump_directory_that_cannot_be_listed_is_reported() {
	let root = scratch::of("find", "unreadable");
	let dir = root.join(LISTEN);
	fs::create_dir_all(&dir).unwrap();
	let unreadable = Locked::unreadable(&dir);

	let error = find(&root).unwrap_err();

	drop(unreadable);
	assert_eq!(error.to_string(), format!("cannot list {}", dir.display()));
}
