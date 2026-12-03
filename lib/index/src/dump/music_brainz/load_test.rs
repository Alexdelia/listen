use std::fs;

use crate::{
	dump::{
		music_brainz::load::load,
		test_support::{edge_count, staged},
	},
	test_support::scratch,
};

#[test]
fn two_related_artists_become_an_edge_read_both_ways() {
	let dump = staged("load_edge");

	load(&dump.root.join("mb"), &dump.link, false, &mut Vec::new()).unwrap();

	assert_eq!(edge_count(&dump.link), 2);
}

#[test]
fn a_gid_that_is_not_a_uuid_fails_the_load_and_leaves_no_link() {
	let dump = staged("load_gid");
	fs::write(dump.root.join("mb").join("artist"), "1\tnot-a-uuid\n2\t2\n").unwrap();

	let error = load(&dump.root.join("mb"), &dump.link, false, &mut Vec::new()).unwrap_err();

	assert!(error.to_string().contains("not-a-uuid"), "{error}");
	assert!(!dump.link.exists());
	assert!(!dump.link.with_extension("writing").exists());
}

#[test]
fn tables_that_are_not_there_fail_the_load() {
	let dir = scratch::of("music_brainz", "load_absent");

	let error = load(
		&dir.join("mb"),
		&dir.join("link.parquet"),
		false,
		&mut Vec::new(),
	)
	.unwrap_err();

	assert!(error.to_string().contains("artist"), "{error}");
}
