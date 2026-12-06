use std::time::{Duration, UNIX_EPOCH};

use listen_clock::{Clock as _, test_support::Manual};

use crate::{
	test_support::clock::{INDEX_BUILT_ON, fixed},
	today::today,
};

const PAST_YEAR_9999: u64 = 253_402_300_800;

#[test]
fn today_is_the_utc_day_the_clock_reads() {
	assert_eq!(today(&fixed()), INDEX_BUILT_ON);
}

#[test]
fn the_last_second_of_a_day_is_still_that_day() {
	let clock = fixed();
	clock.sleep(Duration::from_secs(43_199));

	assert_eq!(today(&clock), INDEX_BUILT_ON);
}

#[test]
fn the_first_second_after_midnight_is_the_next_day() {
	let clock = fixed();
	clock.sleep(Duration::from_hours(12));

	assert_eq!(today(&clock), "2026-08-16");
}

#[test]
fn a_clock_before_the_epoch_reads_the_day_before_it() {
	let clock = Manual::at(
		UNIX_EPOCH
			.checked_sub(Duration::from_secs(1))
			.expect("a time before the epoch"),
	);

	assert_eq!(today(&clock), "1969-12-31");
}

#[test]
fn a_clock_past_the_last_timestamp_jiff_holds_reads_the_day_of_that_timestamp() {
	let clock = Manual::at(
		UNIX_EPOCH
			.checked_add(Duration::from_secs(PAST_YEAR_9999))
			.expect("a time in range"),
	);

	assert_eq!(today(&clock), "9999-12-30");
}
