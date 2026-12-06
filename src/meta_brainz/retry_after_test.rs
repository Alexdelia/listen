use std::{
	iter,
	time::{Duration, SystemTime},
};

use jiff::{SignedDuration, Timestamp, fmt::strtime};
use listen_clock::{Clock as _, test_support::Manual};
use ureq::http::{HeaderMap, HeaderName, HeaderValue};

use crate::meta_brainz::{
	retry_after::{
		ASCTIME, FIXDATE, RESET_IN, RETRY_AFTER, RFC_850, RFC_850_ABBREVIATED, asked, date, said,
		seconds,
	},
	wait::{Taken, too_long, unsaid},
};

const FIRST_OF_2100: &str = "Fri, 01 Jan 2100 00:00:00 GMT";
const CLOCK_TO_FIRST_OF_2100: Duration = Duration::from_millis(2_322_444_799_500);

fn clock() -> Manual {
	Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_add(Duration::from_millis(1_780_000_000_500))
			.expect("a time in range"),
	)
}

fn in_a_while(clock: &Manual, wait: SignedDuration) -> Timestamp {
	Timestamp::try_from(clock.system())
		.expect("a time in range")
		.checked_add(wait)
		.expect("a time in range")
}

fn written(format: &str, at: Timestamp) -> String {
	strtime::format(format, at).expect("a date every format can write")
}

#[test]
fn the_wait_a_service_names_in_seconds_is_the_wait_taken() {
	assert_eq!(seconds("30"), Some(Duration::from_secs(30)));
}

#[test]
fn a_named_wait_is_read_through_the_spaces_around_it() {
	assert_eq!(asked(" 7 ", &clock()), Some(Duration::from_secs(7)));
}

#[test]
fn a_named_wait_longer_than_the_longest_one_is_kept_whole_rather_than_cut_down() {
	assert_eq!(seconds("90"), Some(Duration::from_secs(90)));
}

#[test]
fn a_retry_after_holding_a_date_is_no_number_of_seconds() {
	assert_eq!(seconds("Wed, 21 Oct 2015 07:28:00 GMT"), None);
}

#[test]
fn a_retry_after_holding_a_date_is_read_as_the_wait_until_that_date() {
	let clock = clock();
	let said = written(FIXDATE, in_a_while(&clock, SignedDuration::from_secs(90)));

	let read = asked(&said, &clock).expect("a date names the wait until it");

	assert_eq!(read, Duration::from_millis(89_500));
}

#[test]
fn every_date_form_http_allows_is_read_as_a_wait() {
	let clock = clock();
	let at = in_a_while(&clock, SignedDuration::from_secs(90));

	for format in [FIXDATE, RFC_850, RFC_850_ABBREVIATED, ASCTIME] {
		assert_eq!(
			date(&written(format, at), &clock),
			Some(Duration::from_millis(89_500)),
			"{format} names the wait until it"
		);
	}
}

#[test]
fn a_date_already_gone_by_names_no_wait_to_sit_through() {
	assert_eq!(date("Wed, 21 Oct 2015 07:28:00 GMT", &clock()), None);
	assert_eq!(asked("Wed, 21 Oct 2015 07:28:00 GMT", &clock()), None);
}

#[test]
fn a_date_a_clock_ahead_of_the_service_reads_as_now_names_no_wait_either() {
	let clock = clock();

	assert_eq!(
		date(
			&written(FIXDATE, in_a_while(&clock, SignedDuration::ZERO)),
			&clock
		),
		None
	);
}

#[test]
fn a_wait_naming_no_time_at_all_leaves_the_unsaid_ladder_to_say_it() {
	assert_eq!(asked("0", &clock()), None);
	assert_eq!(Taken::none().wait(asked("0", &clock())), unsaid(0));
}

#[test]
fn a_date_far_past_the_longest_wait_is_given_up_on_rather_than_sat_through() {
	let clock = clock();
	let said = written(FIXDATE, in_a_while(&clock, SignedDuration::from_hours(1)));

	let read = asked(&said, &clock).expect("a date names a wait");

	assert!(too_long(read));
}

#[test]
fn a_retry_after_that_is_neither_seconds_nor_a_date_names_no_wait_at_all() {
	assert_eq!(asked("soon", &clock()), None);
	assert_eq!(asked("", &clock()), None);
}

fn headers(pair_list: &[(&'static str, &'static str)]) -> HeaderMap {
	pair_list
		.iter()
		.map(|pair| {
			(
				HeaderName::from_static(pair.0),
				HeaderValue::from_static(pair.1),
			)
		})
		.collect()
}

#[test]
fn the_retry_after_musicbrainz_sends_is_read_before_the_reset_listenbrainz_sends() {
	assert_eq!(
		said(&headers(&[(RETRY_AFTER, "11"), (RESET_IN, "22")])),
		Some("11")
	);
}

#[test]
fn the_reset_listenbrainz_sends_is_read_when_no_retry_after_stands() {
	assert_eq!(said(&headers(&[(RESET_IN, "22")])), Some("22"));
}

#[test]
fn a_throttling_naming_no_header_at_all_names_no_wait() {
	assert_eq!(said(&HeaderMap::new()), None);
}

#[test]
fn a_header_that_is_no_text_names_no_wait() {
	let headers = iter::once((
		HeaderName::from_static(RETRY_AFTER),
		HeaderValue::from_bytes(&[0xff]).expect("a byte header value"),
	))
	.collect::<HeaderMap>();

	assert_eq!(said(&headers), None);
}

#[test]
fn a_date_whose_weekday_is_not_its_own_names_no_wait() {
	assert_eq!(date(FIRST_OF_2100, &clock()), Some(CLOCK_TO_FIRST_OF_2100));
	assert_eq!(date("Mon, 01 Jan 2100 00:00:00 GMT", &clock()), None);
}

#[test]
fn a_date_is_read_whatever_the_case_of_its_names() {
	assert_eq!(
		date("fri, 01 jan 2100 00:00:00 GMT", &clock()),
		Some(CLOCK_TO_FIRST_OF_2100)
	);
}

#[test]
fn a_date_is_read_through_extra_spaces_inside_it() {
	assert_eq!(
		date("Fri,  01 Jan 2100 00:00:00 GMT", &clock()),
		Some(CLOCK_TO_FIRST_OF_2100)
	);
	assert_eq!(
		date("Fri Jan 1 00:00:00 2100", &clock()),
		Some(CLOCK_TO_FIRST_OF_2100)
	);
}

#[test]
fn an_rfc_850_date_is_read_with_its_weekday_whole_or_abbreviated() {
	let first_of_2050 = Some(Duration::from_millis(744_607_999_500));

	assert_eq!(
		date("Saturday, 01-Jan-50 00:00:00 GMT", &clock()),
		first_of_2050
	);
	assert_eq!(date("Sat, 01-Jan-50 00:00:00 GMT", &clock()), first_of_2050);
}

#[test]
fn an_rfc_850_year_of_69_is_read_as_1969_and_names_no_wait() {
	assert_eq!(date("Tuesday, 01-Jan-69 00:00:00 GMT", &clock()), None);
	assert_eq!(date("Wednesday, 01-Jan-69 00:00:00 GMT", &clock()), None);
}

#[test]
fn a_clock_past_the_last_timestamp_jiff_holds_names_no_wait() {
	let clock = Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_add(Duration::from_hours(70_389_528))
			.expect("a time in range"),
	);

	assert_eq!(date(FIRST_OF_2100, &clock), None);
}
