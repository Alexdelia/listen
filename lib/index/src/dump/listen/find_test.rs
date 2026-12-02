use std::fs;

use crate::dump::listen::{
	find::{STAMP, find},
	test_support::scratch,
	unpacked::LISTEN,
};

#[test]
fn a_directory_without_parquet_is_not_a_dump() {
	let root = scratch("empty");
	let _ = fs::create_dir_all(root.join(LISTEN));

	assert!(find(&root).unwrap_or_default().is_none());
	let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_directory_holding_parquet_is_a_dump() {
	let root = scratch("holding");
	let dir = root.join(LISTEN);
	let _ = fs::create_dir_all(&dir);
	let _ = fs::write(dir.join("0.parquet"), b"");

	assert!(find(&root).unwrap_or_default().is_some());
	let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_dump_is_named_after_its_timestamp() {
	let root = scratch("stamp");
	let dir = root.join(LISTEN);
	let _ = fs::create_dir_all(&dir);
	let _ = fs::write(dir.join("0.parquet"), b"");
	let _ = fs::write(dir.join(STAMP), b"  20260712-000004\n");

	assert_eq!(
		find(&root).unwrap_or_default().map(|dump| dump.name),
		Some("20260712-000004".to_string())
	);
	let _ = fs::remove_dir_all(&root);
}
