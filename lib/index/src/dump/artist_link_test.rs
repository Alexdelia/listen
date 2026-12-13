use std::fs;

use listen_process::test_support::Script;

use crate::{
	dump::{
		artist_link,
		test_support::{reply_list, staged},
	},
	test_support::{accept::Accept, clock::fixed, said::said},
};

#[test]
fn an_artist_link_that_stands_is_left_alone() {
	let dump = staged("link_standing");
	fs::write(&dump.link, "built").unwrap();
	let script = Script::new(Vec::new());
	let mut err = Vec::new();
	let served = dump.served();

	artist_link(
		&served.mirror(&script, &fixed()),
		&mut err,
		false,
		&dump.cache,
		&dump.link,
		&Accept,
	)
	.unwrap();

	assert_eq!(script.calls(), Vec::new());
	assert_eq!(said(&err), "");
	assert_eq!(fs::read(&dump.link).unwrap(), b"built");
}

#[test]
fn an_artist_link_that_is_missing_is_built_from_the_dump() {
	let dump = staged("link_missing");
	let script = Script::new(reply_list());
	let served = dump.served();

	artist_link(
		&served.mirror(&script, &fixed()),
		&mut Vec::new(),
		false,
		&dump.cache,
		&dump.link,
		&Accept,
	)
	.unwrap();

	assert!(dump.link.exists());
	assert_eq!(script.calls().len(), 5);
}

#[test]
fn an_artist_link_that_cannot_be_built_is_an_error() {
	let dump = staged("link_unbuilt");
	let served = dump.served();

	let error = artist_link(
		&served.mirror(&Script::new(Vec::new()), &fixed()),
		&mut Vec::new(),
		false,
		&dump.cache,
		&dump.link,
		&Accept,
	)
	.unwrap_err();

	assert!(error.to_string().starts_with("failed to execute rsync"));
	assert!(!dump.link.exists());
}

#[test]
fn a_cache_that_cannot_hold_the_dump_root_is_an_error() {
	let dump = staged("link_unrooted");
	fs::write(dump.cache.join("occupied"), "").unwrap();
	let script = Script::new(reply_list());
	let served = dump.served();

	let error = artist_link(
		&served.mirror(&script, &fixed()),
		&mut Vec::new(),
		false,
		&dump.cache.join("occupied"),
		&dump.link,
		&Accept,
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		format!(
			"cannot create {}",
			dump.cache.join("occupied").join("dump").display()
		)
	);
	assert_eq!(script.calls(), Vec::new());
}
