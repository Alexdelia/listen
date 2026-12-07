use std::time::{Duration, UNIX_EPOCH};

use jiff::Timestamp;

use crate::{
	test_support::{Manual, before_jiff_range, past_jiff_range},
	timestamp::timestamp,
};

#[test]
fn the_timestamp_is_the_time_the_clock_reads() {
	let clock = Manual::at(
		UNIX_EPOCH
			.checked_add(Duration::from_millis(1_000_120))
			.unwrap(),
	);

	assert_eq!(
		timestamp(&clock),
		Timestamp::new(1_000, 120_000_000).unwrap()
	);
}

#[test]
fn a_clock_before_the_first_timestamp_jiff_holds_reads_that_timestamp() {
	assert_eq!(timestamp(&before_jiff_range()), Timestamp::MIN);
}

#[test]
fn a_clock_past_the_last_timestamp_jiff_holds_reads_that_timestamp() {
	assert_eq!(timestamp(&past_jiff_range()), Timestamp::MAX);
}
