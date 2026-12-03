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

	let _ = discard(&mut Vec::new(), &listen(dir.clone()), false);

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

	let _ = discard(&mut Vec::new(), &listen(dir.clone()), false);

	assert!(!dir.exists());
	assert!(elsewhere.exists(), "the link target must survive");
	let _ = fs::remove_dir_all(&root);
}

#[test]
fn discarding_what_is_already_gone_is_not_an_error() {
	let root = scratch("gone");

	assert!(discard(&mut Vec::new(), &listen(root.join(LISTEN)), false).is_ok());
	let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_kept_dump_stays_and_the_release_is_not_announced() {
	let root = scratch("kept");
	let dir = root.join(LISTEN);
	let _ = fs::create_dir_all(&dir);
	let mut out = Vec::new();

	let _ = discard(&mut out, &listen(dir.clone()), true);

	assert!(dir.exists());
	assert!(!String::from_utf8_lossy(&out).contains("releasing"));
	let _ = fs::remove_dir_all(&root);
}
