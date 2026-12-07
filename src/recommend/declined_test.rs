use std::fs;

use crate::{
	declaration::Source,
	recommend::{
		declined::{add, load},
		test_support::Ground,
	},
};

fn mbid(byte: u8) -> Source {
	Source::from_bytes([byte; 16])
}

#[test]
fn nothing_is_declined_before_anything_is_added() {
	let ground = Ground::new("declined_none");

	assert!(load(ground.cache()).unwrap().is_empty());
}

#[test]
fn what_is_declined_is_remembered_in_the_cache() {
	let ground = Ground::new("declined_added");

	add(ground.cache(), mbid(1)).unwrap();
	add(ground.cache(), mbid(2)).unwrap();

	let declined = load(ground.cache()).unwrap();
	assert_eq!(declined.len(), 2);
	assert!(declined.contains(&mbid(1)));
	assert!(declined.contains(&mbid(2)));
}

#[test]
fn a_line_that_is_no_mbid_is_left_out() {
	let ground = Ground::new("declined_garbage");
	fs::write(
		ground.cache().join("declined"),
		format!("not an mbid\n  {}  \n\n", mbid(3)),
	)
	.unwrap();

	let declined = load(ground.cache()).unwrap();

	assert_eq!(declined.len(), 1);
	assert!(declined.contains(&mbid(3)));
}

#[test]
fn a_declined_file_the_cache_cannot_read_fails_the_load() {
	let ground = Ground::new("declined_unreadable");
	fs::create_dir_all(ground.cache().join("declined")).unwrap();

	let error = load(ground.cache()).unwrap_err();

	assert!(error.to_string().starts_with("cannot read "), "{error}");
}

#[test]
fn a_declined_file_the_cache_cannot_append_to_fails_the_add() {
	let ground = Ground::new("declined_unwritable");
	fs::create_dir_all(ground.cache().join("declined")).unwrap();

	let error = add(ground.cache(), mbid(1)).unwrap_err();

	assert!(error.to_string().starts_with("cannot open "), "{error}");
}
