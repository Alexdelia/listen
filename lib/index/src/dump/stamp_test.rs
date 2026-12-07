use crate::dump::stamp::{key, published, reach};

const PREFIX: &str = "listenbrainz-dump-";
const FULL: &str = "-full";
const INCREMENTAL: &str = "-incremental";

#[test]
fn a_dump_timestamp_becomes_a_comparable_key() {
	assert_eq!(
		key("2026-07-12 00:00:04.001868+00:00"),
		Some(20_260_712_000_004)
	);
}

#[test]
fn a_timestamp_without_sub_second_precision_still_becomes_a_key() {
	assert_eq!(key("2026-07-12 00:00:04"), Some(20_260_712_000_004));
}

#[test]
fn a_timezone_offset_never_reaches_the_key() {
	assert_eq!(
		key("2026-08-21 00:00:03.155180+00:00"),
		key("2026-08-21 00:00:03.999999+05:30")
	);
}

#[test]
fn text_that_is_not_a_timestamp_has_no_key() {
	assert_eq!(key("LATEST"), None);
	assert_eq!(key(""), None);
	assert_eq!(key("2026-07-12"), None);
}

#[test]
fn a_published_name_yields_its_number_and_what_it_reaches() {
	let name = published("listenbrainz-dump-2593-20260712-000004-full", PREFIX, FULL);

	assert_eq!(name.as_ref().map(|found| found.number), Some(2593));
	assert_eq!(name.map(|found| found.reach), Some(20_260_712_000_004));
}

#[test]
fn what_a_full_dump_reaches_lines_up_with_the_timestamp_it_carries() {
	assert_eq!(
		published("listenbrainz-dump-2593-20260712-000004-full", PREFIX, FULL)
			.map(|published| published.reach),
		key("2026-07-12 00:00:04.001868+00:00")
	);
}

#[test]
fn what_an_incremental_reaches_lines_up_with_the_timestamp_it_ends_on() {
	assert_eq!(
		published(
			"listenbrainz-dump-2636-20260822-000002-incremental",
			PREFIX,
			INCREMENTAL
		)
		.map(|published| published.reach),
		key("2026-08-22 00:00:02.641933+00:00")
	);
}

#[test]
fn a_name_of_the_other_kind_is_not_published_under_this_suffix() {
	assert!(
		published(
			"listenbrainz-dump-2636-20260822-000002-incremental",
			PREFIX,
			FULL
		)
		.is_none()
	);
	assert!(published("LATEST", PREFIX, FULL).is_none());
}

#[test]
fn a_timestamp_reaches_its_key() {
	assert_eq!(
		reach("2026-07-12 00:00:04.001868+00:00").unwrap(),
		20_260_712_000_004
	);
}

#[test]
fn a_timestamp_that_has_no_key_cannot_be_reached_and_says_how_to_start_over() {
	let error = reach("LATEST").unwrap_err();

	assert_eq!(error.to_string(), "cannot read the timestamp LATEST");
	assert_eq!(
		error.help().map(|help| help.to_string()),
		Some("delete the index to build it again from a dump".to_owned())
	);
}

#[test]
fn a_name_whose_number_is_not_one_is_not_published() {
	assert!(
		published(
			"listenbrainz-dump-latest-20260712-000004-full",
			PREFIX,
			FULL
		)
		.is_none()
	);
}

#[test]
fn a_name_cut_before_its_date_or_time_is_not_published() {
	assert!(published("listenbrainz-dump-2593-full", PREFIX, FULL).is_none());
	assert!(published("listenbrainz-dump-2593-20260712-full", PREFIX, FULL).is_none());
}

#[test]
fn a_name_whose_date_and_time_are_not_digits_is_not_published() {
	assert!(published("listenbrainz-dump-2593-2026071x-000004-full", PREFIX, FULL).is_none());
}
