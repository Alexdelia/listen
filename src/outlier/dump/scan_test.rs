use std::fs;

use console::strip_ansi_codes;

use crate::{
	outlier::{
		cache,
		dump::{
			held::Carried,
			scan::scanned,
			test_support::{Bench, DUMP, LATEST, MBID, known, plays, unpacked},
		},
	},
	world::test_support::Refusing,
};

const NAME: &str = "rob";

#[test]
fn a_listener_nobody_names_is_scanned_into_nothing() {
	let bench = Bench::new("dump_scan_nameless");
	unpacked(bench.cache());
	let mut out = Vec::new();

	let held = scanned(&bench.access(), &mut out, &mut Vec::new(), NAME, None).unwrap();

	assert!(held.is_none());
	assert_eq!(
		strip_ansi_codes(&String::from_utf8(out).unwrap()),
		"reading own listen off the unpacked dump, once per dump\n"
	);
	assert!(cache::dump::read(bench.cache(), NAME).unwrap().is_none());
}

#[test]
fn own_listens_are_counted_off_the_dump_and_cached() {
	let bench = Bench::new("dump_scan_counted");
	known(bench.cache(), NAME);
	unpacked(bench.cache());

	let held = scanned(
		&bench.access(),
		&mut Vec::new(),
		&mut Vec::new(),
		NAME,
		None,
	)
	.unwrap()
	.unwrap();

	assert_eq!(held.dump, DUMP);
	assert_eq!(held.reach(), DUMP);
	assert_eq!(plays(&held, MBID), Some(1));
	assert_eq!(held.covered, 1_783_803_600);
	let cached = cache::dump::read(bench.cache(), NAME).unwrap().unwrap();
	assert_eq!(plays(&cached, MBID), Some(1));
}

#[test]
fn what_was_folded_before_is_carried_onto_the_count_read_again() {
	let bench = Bench::new("dump_scan_carried");
	known(bench.cache(), NAME);
	unpacked(bench.cache());
	let carried = Carried {
		covered: 1_787_356_802,
		..Carried::of(LATEST)
	};

	let held = scanned(
		&bench.access(),
		&mut Vec::new(),
		&mut Vec::new(),
		NAME,
		Some(carried),
	)
	.unwrap()
	.unwrap();

	assert_eq!(held.reach(), LATEST);
	assert_eq!(held.covered, 1_787_356_802);
}

#[test]
fn a_reading_notice_that_cannot_be_said_stops_the_scan() {
	let bench = Bench::new("dump_scan_unsaid");

	let error = scanned(&bench.access(), &mut Refusing, &mut Vec::new(), NAME, None)
		.err()
		.unwrap();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn a_listener_lookup_that_cannot_be_said_stops_the_scan() {
	let bench = Bench::new("dump_scan_lookup_unsaid");
	unpacked(bench.cache());

	let error = scanned(&bench.access(), &mut Vec::new(), &mut Refusing, NAME, None)
		.err()
		.unwrap();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn counts_that_cannot_be_cached_stop_the_scan() {
	let bench = Bench::new("dump_scan_uncached");
	known(bench.cache(), NAME);
	unpacked(bench.cache());
	fs::create_dir_all(bench.cache().join("own").join("rob.json")).unwrap();

	let error = scanned(
		&bench.access(),
		&mut Vec::new(),
		&mut Vec::new(),
		NAME,
		None,
	)
	.err()
	.unwrap();

	assert!(error.to_string().starts_with("cannot write "));
}
