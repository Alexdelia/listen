use std::io::Write;

use console::strip_ansi_codes;

use crate::outlier::dump::{
	say::{announce, another_dump, at, merged_in, reading, stuck_at},
	test_support::{Bench, DUMP, held},
};

fn said(write: impl FnOnce(&mut dyn Write) -> miette::Result<()>) -> String {
	let mut out = Vec::new();
	write(&mut out).unwrap();

	strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned()
}

#[test]
fn a_timestamp_is_told_as_a_date_and_a_time() {
	assert_eq!(at(1_783_802_344), "2026-07-11 20:39");
}

#[test]
fn a_timestamp_out_of_range_is_told_as_nothing() {
	assert_eq!(at(i64::MAX), "");
}

#[test]
fn another_dump_names_the_one_read_instead() {
	assert_eq!(
		said(|out| another_dump(out, DUMP)),
		format!(
			"the dump unpacked is not the one the counts were read off, reading {DUMP} \
			up and asking for every incremental since\n"
		)
	);
}

#[test]
fn a_merged_count_is_read_up_again() {
	assert_eq!(
		said(merged_in),
		"the cached count cannot tell the dump from what was folded onto it, \
		reading the dump up again and asking for every incremental since\n"
	);
}

#[test]
fn a_stuck_count_names_where_it_stopped() {
	assert_eq!(
		said(|out| stuck_at(out, "END_TIMESTAMP")),
		"the counts stopped at END_TIMESTAMP, which no dump can be held against, \
		reading the dump up again and asking for every incremental since\n"
	);
}

#[test]
fn reading_says_it_happens_once_per_dump() {
	assert_eq!(
		said(reading),
		"reading own listen off the unpacked dump, once per dump\n"
	);
}

#[test]
fn the_announce_tells_how_much_and_how_far_the_counts_reach() {
	let bench = Bench::new("dump_say_announce");

	assert_eq!(
		said(|out| announce(out, &bench.clock, "rob", &held())),
		"0 recording off the dump for rob, covering up to 2026-07-12 00:00 \
		(3 day ago, last listen 2026-07-12 00:00, --refresh to read the dump again)\n\n"
	);
}

#[test]
fn a_timestamp_before_the_epoch_is_told_as_the_time_it_names() {
	assert_eq!(at(-1), "1969-12-31 23:59");
}

#[test]
fn a_timestamp_past_the_last_one_jiff_holds_is_told_as_nothing() {
	assert_eq!(at(253_402_207_200), "9999-12-30 22:00");
	assert_eq!(at(253_402_300_799), "");
}
