use std::fs;

use miette::miette;

use crate::{
	declaration::{Entry, Quality, value},
	endpoint::test_support::Local,
	sync::{
		rate::{
			cache::{Submitted, write},
			pending,
		},
		test_support::{client, source, wire},
	},
	test_support::Scratch,
};

fn declared(number: u128, quality: Quality) -> Entry {
	Entry {
		source: source(number),
		quality,
		playlist: Vec::new(),
	}
}

#[test]
fn without_a_client_nothing_is_pending() {
	let local = Local::in_turn(Vec::new());
	let scratch = Scratch::new("rate_pending_no_client");

	let found = pending(
		&[declared(1, 0)],
		None,
		Ok(scratch.path().to_path_buf()),
		wire(&local),
		&mut Vec::new(),
	)
	.expect("no client is no error");

	assert!(found.is_none());
}

#[test]
fn values_already_submitted_are_left_out() {
	let local = Local::in_turn(Vec::new());
	let scratch = Scratch::new("rate_pending_submitted");
	let submitted = Submitted::from([(source(1), value::from_q(0)), (source(2), value::from_q(1))]);
	write(scratch.path(), &submitted).expect("the cache is planted");

	let found = pending(
		&[declared(1, 0), declared(2, 2), declared(3, 4)],
		Some(client()),
		Ok(scratch.path().to_path_buf()),
		wire(&local),
		&mut Vec::new(),
	)
	.expect("pending")
	.expect("a client makes ratings pending");

	assert_eq!(
		found.rating,
		[(source(2), value::from_q(2)), (source(3), value::from_q(4))]
	);
	assert_eq!(found.submitted, submitted);
}

#[test]
fn an_unreadable_cache_is_an_error() {
	let local = Local::in_turn(Vec::new());
	let scratch = Scratch::new("rate_pending_unreadable");
	fs::create_dir_all(scratch.path().join("rating.json")).expect("a dir stands in the way");

	assert!(
		pending(
			&[declared(1, 0)],
			Some(client()),
			Ok(scratch.path().to_path_buf()),
			wire(&local),
			&mut Vec::new(),
		)
		.is_err()
	);
}

#[test]
fn without_a_client_a_missing_cache_root_is_no_error() {
	let local = Local::in_turn(Vec::new());

	let found = pending(
		&[declared(1, 0)],
		None,
		Err(miette!("cannot locate a cache directory")),
		wire(&local),
		&mut Vec::new(),
	)
	.expect("the cache root is only needed with a client");

	assert!(found.is_none());
}

#[test]
fn with_a_client_a_missing_cache_root_is_the_error() {
	let local = Local::in_turn(Vec::new());

	let error = pending(
		&[declared(1, 0)],
		Some(client()),
		Err(miette!("cannot locate a cache directory")),
		wire(&local),
		&mut Vec::new(),
	)
	.err()
	.expect("a client needs the cache root");

	assert_eq!(error.to_string(), "cannot locate a cache directory");
}
