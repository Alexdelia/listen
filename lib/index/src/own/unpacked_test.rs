use std::fs;

use crate::{
	own::{
		test_support::{AAAA, OWN, listen, unpacked as plant},
		unpacked::{dumped, stamped, unpacked},
	},
	test_support::{refusing::Refusing, said::said, scratch},
};

const STAMP: &str = "2026-07-12 00:00:04.001868+00:00";

#[test]
fn a_dump_directory_without_its_timestamp_is_no_dump_to_count_off() {
	assert!(stamped("2026-07-12 00:00:04.001868+00:00"));
	assert!(stamped("2026-07-12 00:00:04"));
	assert!(!stamped("listen"));
	assert!(!stamped("LATEST"));
	assert!(!stamped(""));
}

#[test]
fn the_unpacked_dump_is_named_after_its_timestamp() {
	let cache = scratch::of("unpacked", "named");
	plant(&cache, STAMP, &[listen(OWN, AAAA, "2026-07-01 10:00:00")]);
	let mut err = Vec::new();

	let name = unpacked(&mut err, &cache).unwrap();

	assert_eq!(name, Some(STAMP.to_owned()));
	assert_eq!(said(&err), "");
}

#[test]
fn a_cache_holding_no_unpacked_dump_has_no_name_to_give() {
	let cache = scratch::of("unpacked", "none");

	assert_eq!(unpacked(&mut Vec::new(), &cache).unwrap(), None);
}

#[test]
fn an_unpacked_dump_without_a_readable_timestamp_is_left_out_and_said_so() {
	let cache = scratch::of("unpacked", "unstamped");
	plant(
		&cache,
		"LATEST",
		&[listen(OWN, AAAA, "2026-07-01 10:00:00")],
	);
	let mut err = Vec::new();

	let name = unpacked(&mut err, &cache).unwrap();

	assert_eq!(name, None);
	assert_eq!(
		said(&err),
		"the unpacked dump LATEST carries no readable timestamp, \
		its listens stay out of the counts until it is fetched again\n"
	);
}

#[test]
fn an_unpacked_dump_the_writer_refuses_to_report_is_an_error() {
	let cache = scratch::of("unpacked", "refused");
	plant(
		&cache,
		"LATEST",
		&[listen(OWN, AAAA, "2026-07-01 10:00:00")],
	);

	let error = unpacked(&mut Refusing::to_say("unpacked dump"), &cache).unwrap_err();

	assert_eq!(error.to_string(), "refused to say unpacked dump");
}

#[test]
fn a_cache_whose_dump_directory_cannot_be_made_has_no_dump_to_look_at() {
	let cache = scratch::of("unpacked", "blocked");
	fs::write(cache.join("dump"), "a file").unwrap();

	let error = unpacked(&mut Vec::new(), &cache).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", cache.join("dump").display())
	);
}

#[test]
fn the_dump_to_count_off_is_the_one_unpacked_under_the_cache() {
	let cache = scratch::of("unpacked", "dumped");
	plant(&cache, STAMP, &[listen(OWN, AAAA, "2026-07-01 10:00:00")]);

	let listen = dumped(&mut Vec::new(), &cache).unwrap().unwrap();

	assert_eq!(listen.dir, cache.join("dump").join("listen"));
	assert_eq!(listen.name, STAMP);
}
