use std::fs;

use crate::{dump::root, test_support::scratch};

#[test]
fn the_dump_root_is_a_dump_folder_made_under_the_cache() {
	let cache = scratch::of("root", "made");

	let dump = root(&cache).unwrap();

	assert_eq!(dump, cache.join("dump"));
	assert!(dump.is_dir());
}

#[test]
fn a_dump_root_that_stands_is_handed_back_untouched() {
	let cache = scratch::of("root", "standing");
	fs::create_dir_all(cache.join("dump")).unwrap();
	fs::write(cache.join("dump").join("LATEST"), "kept").unwrap();

	let dump = root(&cache).unwrap();

	assert_eq!(fs::read(dump.join("LATEST")).unwrap(), b"kept");
}

#[test]
fn a_cache_that_is_a_file_cannot_hold_the_dump_root() {
	let cache = scratch::of("root", "file");
	fs::write(cache.join("occupied"), "").unwrap();

	let error = root(&cache.join("occupied")).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!(
			"cannot create {}",
			cache.join("occupied").join("dump").display()
		)
	);
}
