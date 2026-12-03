use std::time::Duration;

use listen_clock::Clock as _;

use crate::{
	test_support::clock::{INDEX_BUILT_ON, fixed},
	today::today,
};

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
