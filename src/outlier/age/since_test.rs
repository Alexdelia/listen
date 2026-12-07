use std::time::{Duration, SystemTime};

use listen_clock::test_support::Manual;

use crate::outlier::age::since::{SECOND_PER_DAY, days_between, days_since};

fn clock_at(second: u64) -> Manual {
	Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_add(Duration::from_secs(second))
			.expect("a time after the epoch"),
	)
}

#[test]
fn a_timestamp_is_counted_in_whole_days_back_from_the_clock() {
	let clock = clock_at(10 * SECOND_PER_DAY + 100);

	let days = days_since(&clock, i64::try_from(3 * SECOND_PER_DAY).unwrap()).unwrap();

	assert_eq!(days, 7);
}

#[test]
fn a_timestamp_after_the_clock_counts_no_day() {
	let clock = clock_at(SECOND_PER_DAY);

	let days = days_since(&clock, i64::try_from(5 * SECOND_PER_DAY).unwrap()).unwrap();

	assert_eq!(days, 0);
}

#[test]
fn a_timestamp_before_the_epoch_counts_from_the_epoch() {
	let clock = clock_at(2 * SECOND_PER_DAY);

	assert_eq!(days_since(&clock, -5).unwrap(), 2);
}

#[test]
fn a_clock_before_the_epoch_is_refused() {
	let clock = Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_sub(Duration::from_secs(1))
			.expect("a time before the epoch"),
	);

	let error = days_since(&clock, 0).unwrap_err();

	assert_eq!(error.to_string(), "system clock is before the unix epoch");
}

#[test]
fn the_days_between_a_second_and_a_timestamp_are_whole_ones() {
	assert_eq!(days_between(10 * SECOND_PER_DAY + 5, 0), 10);
	assert_eq!(
		days_between(SECOND_PER_DAY, i64::try_from(2 * SECOND_PER_DAY).unwrap()),
		0
	);
	assert_eq!(days_between(3 * SECOND_PER_DAY, -1), 3);
}
