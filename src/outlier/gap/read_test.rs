use std::time::{Duration, SystemTime};

use listen_clock::test_support::Manual;
use listen_index::own::Gap;

use crate::{
	outlier::gap::{covered, seconds},
	world::test_support::Refusing,
};

const FROM: &str = "2026-07-12 00:00:04.001868+00:00";
const TO: &str = "2026-07-23 00:00:03.690928+00:00";
const TWENTY_DAY_AFTER_FROM: u64 = 1_785_542_404;

fn gap(from: &str, to: &str) -> Gap {
	Gap {
		from: from.to_owned(),
		to: to.to_owned(),
	}
}

fn clock_twenty_day_after_from() -> Manual {
	Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_add(Duration::from_secs(TWENTY_DAY_AFTER_FROM))
			.expect("a time after the epoch"),
	)
}

#[test]
fn a_timestamp_is_read_with_or_without_the_offset_it_carries() {
	assert_eq!(
		seconds("2026-07-12 00:00:04.001868+00:00"),
		Some(1_783_814_404)
	);
	assert_eq!(seconds("2026-07-12 00:00:04"), Some(1_783_814_404));
	assert_eq!(seconds("listen"), None);
}

#[test]
fn a_window_that_cannot_be_read_leaves_the_others_standing() {
	let (mut out, mut err) = (Vec::new(), Vec::new());

	let covered = covered(
		&clock_twenty_day_after_from(),
		&mut out,
		&mut err,
		0,
		&[gap("listen", TO), gap(FROM, TO)],
	)
	.unwrap();

	assert_eq!(covered.gap.len(), 1);
	assert_eq!(covered.gap[0].days(), 11);
}

#[test]
fn a_window_is_read_as_the_days_it_lies_before_the_clock() {
	let (mut out, mut err) = (Vec::new(), Vec::new());

	let covered = covered(
		&clock_twenty_day_after_from(),
		&mut out,
		&mut err,
		7,
		&[gap(FROM, TO)],
	)
	.unwrap();

	assert_eq!(covered.ago, 7);
	assert_eq!(covered.gap[0].from, 20);
	assert_eq!(covered.gap[0].to, 9);
}

#[test]
fn a_window_no_dump_covered_is_told_on_out_with_the_days_it_holds() {
	let (mut out, mut err) = (Vec::new(), Vec::new());

	let covered = covered(
		&clock_twenty_day_after_from(),
		&mut out,
		&mut err,
		0,
		&[gap(FROM, TO)],
	)
	.unwrap();

	assert_eq!(covered.gap.len(), 1);
	assert_eq!(
		console::strip_ansi_codes(&String::from_utf8(out).unwrap()),
		format!(
			"1 window no dump covered, 11 day of listens out of the counts\n\
			{FROM} to {TO} (11 day)\n"
		)
	);
	assert_eq!(err, b"");
}

#[test]
fn no_window_leaves_out_and_err_silent() {
	let (mut out, mut err) = (Vec::new(), Vec::new());

	let covered = covered(&clock_twenty_day_after_from(), &mut out, &mut err, 4, &[]).unwrap();

	assert!(covered.gap.is_empty());
	assert_eq!((out, err), (Vec::new(), Vec::new()));
}

#[test]
fn a_window_that_cannot_be_read_is_told_on_err_and_counted_as_covered() {
	let (mut out, mut err) = (Vec::new(), Vec::new());

	let covered = covered(
		&clock_twenty_day_after_from(),
		&mut out,
		&mut err,
		0,
		&[gap("listen", TO)],
	)
	.unwrap();

	assert!(covered.gap.is_empty());
	assert_eq!(
		console::strip_ansi_codes(&String::from_utf8(err).unwrap()),
		format!(
			"cannot read the window listen to {TO}, the days it holds are counted as covered\n"
		)
	);
	assert_eq!(out, b"");
}

#[test]
fn a_clock_before_the_epoch_stops_the_reading_of_a_window() {
	let (mut out, mut err) = (Vec::new(), Vec::new());
	let clock = Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_sub(Duration::from_secs(1))
			.expect("a time before the epoch"),
	);

	let error = covered(&clock, &mut out, &mut err, 0, &[gap(FROM, TO)])
		.err()
		.unwrap();

	assert_eq!(error.to_string(), "system clock is before the unix epoch");
}

#[test]
fn an_out_that_refuses_stops_the_report_of_the_windows() {
	let mut err = Vec::new();

	let error = covered(
		&clock_twenty_day_after_from(),
		&mut Refusing,
		&mut err,
		0,
		&[gap(FROM, TO)],
	)
	.err()
	.unwrap();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn an_err_that_refuses_stops_the_report_of_an_unreadable_window() {
	let mut out = Vec::new();

	let error = covered(
		&clock_twenty_day_after_from(),
		&mut out,
		&mut Refusing,
		0,
		&[gap("listen", TO)],
	)
	.err()
	.unwrap();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn an_offset_other_than_utc_is_taken_off_the_time_it_stamps() {
	assert_eq!(seconds("2026-07-12 00:00:04+02:00"), Some(1_783_807_204));
	assert_eq!(seconds("2026-07-12 00:00:04-05:30"), Some(1_783_834_204));
}

#[test]
fn an_offset_is_read_without_its_colon_or_after_a_space() {
	assert_eq!(seconds("2026-07-12 00:00:04+0200"), Some(1_783_807_204));
	assert_eq!(seconds("2026-07-12 00:00:04 +00:00"), Some(1_783_814_404));
}

#[test]
fn a_leap_second_is_read_as_the_second_before_it() {
	assert_eq!(seconds("2026-07-12 00:00:60"), Some(1_783_814_459));
	assert_eq!(seconds("2026-07-12 00:00:61"), None);
}

#[test]
fn a_leap_day_is_read_only_in_a_leap_year() {
	assert_eq!(seconds("2024-02-29 00:00:00"), Some(1_709_164_800));
	assert_eq!(seconds("2026-02-29 00:00:00"), None);
}

#[test]
fn a_fraction_finer_than_a_nanosecond_is_no_stamp() {
	assert_eq!(
		seconds("2026-07-12 00:00:04.123456789"),
		Some(1_783_814_404)
	);
	assert_eq!(seconds("2026-07-12 00:00:04.1234567891"), None);
}

#[test]
fn a_stamp_with_anything_after_it_is_no_stamp() {
	assert_eq!(seconds("2026-07-12 00:00:04 "), None);
	assert_eq!(seconds("2026-07-12T00:00:04"), None);
	assert_eq!(seconds("2026-07-12 00:00:04Z"), None);
}
