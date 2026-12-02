use std::fs;

use crate::dump::listen::{
	release::discard,
	test_support::{listen, scratch},
	unpacked::LISTEN,
};

#[test]
fn discarding_removes_the_dump() {
	let root = scratch("discard");
	let dir = root.join(LISTEN);
	let _ = fs::create_dir_all(&dir);
	let _ = fs::write(dir.join("0.parquet"), b"payload");

	let _ = discard(&listen(dir.clone()));

	assert!(!dir.exists());
	let _ = fs::remove_dir_all(&root);
}

#[test]
fn discarding_a_linked_dump_leaves_what_it_points_at_alone() {
	let root = scratch("linked");
	let dir = root.join(LISTEN);
	let elsewhere = root.join("elsewhere.parquet");
	let _ = fs::create_dir_all(&dir);
	let _ = fs::write(&elsewhere, b"payload");
	let _ = std::os::unix::fs::symlink(&elsewhere, dir.join("0.parquet"));

	let _ = discard(&listen(dir.clone()));

	assert!(!dir.exists());
	assert!(elsewhere.exists(), "the link target must survive");
	let _ = fs::remove_dir_all(&root);
}

#[test]
fn discarding_what_is_already_gone_is_not_an_error() {
	let root = scratch("gone");

	assert!(discard(&listen(root.join(LISTEN))).is_ok());
	let _ = fs::remove_dir_all(&root);
}
