use std::fs;

use crate::test_support::scratch;

use super::decline::{decline, declined};

#[test]
fn nothing_is_declined_until_a_dump_is_declined() {
	let root = scratch::of("decline", "none");

	assert_eq!(declined(&root), None);
}

#[test]
fn a_declined_dump_is_remembered_by_name() {
	let root = scratch::of("decline", "remembered");

	decline(&root, "listenbrainz-dump-2593-20260712-000004-full").unwrap();

	assert_eq!(
		declined(&root).as_deref(),
		Some("listenbrainz-dump-2593-20260712-000004-full")
	);
}

#[test]
fn the_declined_name_is_read_without_its_surrounding_whitespace() {
	let root = scratch::of("decline", "trimmed");
	fs::write(root.join("declined-full"), "  a-dump \n").unwrap();

	assert_eq!(declined(&root).as_deref(), Some("a-dump"));
}

#[test]
fn a_decline_that_cannot_be_written_is_reported() {
	let root = scratch::of("decline", "unwritable");
	fs::create_dir_all(root.join("declined-full")).unwrap();

	let error = decline(&root, "a-dump").unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot write {}", root.join("declined-full").display())
	);
}
