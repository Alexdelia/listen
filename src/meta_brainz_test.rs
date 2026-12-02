use std::{cell::Cell, time::Duration};

use chrono::Utc;
use miette::miette;
use ureq::{
	Body,
	http::{HeaderMap, HeaderValue, Response, StatusCode},
};

use crate::meta_brainz::{
	ASCTIME, FIXDATE, GaveUp, LONGEST_WAIT, MARGIN, RESET_IN, RETRY, RETRY_AFTER, RFC_850, Resend,
	Taken, UNSAID_WAIT, asked, date, gave_up, gave_up_on, held, said, seconds, sent, sit_through,
	throttled, too_long, unsaid,
};

fn throttling(wait: &str) -> Response<Body> {
	Response::builder()
		.status(StatusCode::TOO_MANY_REQUESTS)
		.header(RETRY_AFTER, wait)
		.body(Body::builder().data(""))
		.expect("a throttling response is well formed")
}

fn answered() -> Response<Body> {
	Response::builder()
		.status(StatusCode::OK)
		.body(Body::builder().data("answered"))
		.expect("an answered response is well formed")
}

#[test]
fn a_request_that_must_not_be_sent_twice_is_left_at_one_attempt_when_it_is_throttled() {
	let taken = Cell::new(0);

	let e = sent(
		"https://not.sent.again.test/oauth2/token",
		|| {
			taken.set(taken.get() + 1);

			Ok(throttling("1"))
		},
		"failed to reach musicbrainz oauth",
		Resend::Never,
	)
	.err()
	.expect("a throttled request that must not be sent twice gives up");

	assert_eq!(taken.get(), 1);
	assert!(gave_up(&e));
}

#[test]
fn a_request_that_can_be_sent_again_is_sent_again_once_the_wait_is_out() {
	let taken = Cell::new(0);

	let answer = sent(
		"https://sent.again.test/ws/2/rating",
		|| {
			taken.set(taken.get() + 1);

			Ok(if taken.get() == 1 {
				throttling("0")
			} else {
				answered()
			})
		},
		"failed to submit rating",
		Resend::Safe,
	)
	.expect("the attempt made once the wait is out is answered");

	assert_eq!(taken.get(), 2);
	assert_eq!(answer.status, StatusCode::OK);
	assert_eq!(answer.body, "answered");
}

#[test]
fn the_two_statuses_that_mean_slow_down_are_the_only_ones_waited_out() {
	assert!(throttled(StatusCode::TOO_MANY_REQUESTS));
	assert!(throttled(StatusCode::SERVICE_UNAVAILABLE));

	assert!(!throttled(StatusCode::OK));
	assert!(!throttled(StatusCode::NO_CONTENT));
	assert!(!throttled(StatusCode::NOT_FOUND));
	assert!(!throttled(StatusCode::INTERNAL_SERVER_ERROR));
}

#[test]
fn the_wait_a_service_names_in_seconds_is_the_wait_taken() {
	assert_eq!(seconds("30"), Some(Duration::from_secs(30)));
}

#[test]
fn a_named_wait_is_read_through_the_spaces_around_it() {
	assert_eq!(asked(" 7 "), Some(Duration::from_secs(7)));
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
	let at = Utc::now() + chrono::TimeDelta::seconds(90);
	let said = at.format(FIXDATE).to_string();

	let read = asked(&said).expect("a date names the wait until it");

	assert!(read > Duration::from_secs(85) && read <= Duration::from_secs(90));
}

#[test]
fn every_date_form_http_allows_is_read_as_a_wait() {
	let at = Utc::now() + chrono::TimeDelta::seconds(90);

	for format in [FIXDATE, RFC_850, ASCTIME] {
		let read = date(&at.format(format).to_string())
			.unwrap_or_else(|| panic!("{format} names the wait until it"));

		assert!(read > Duration::from_secs(85) && read <= Duration::from_secs(90));
	}
}

#[test]
fn a_date_already_gone_by_names_no_wait_to_sit_through() {
	assert_eq!(date("Wed, 21 Oct 2015 07:28:00 GMT"), None);
	assert_eq!(asked("Wed, 21 Oct 2015 07:28:00 GMT"), None);
}

#[test]
fn a_date_a_clock_ahead_of_the_service_reads_as_now_names_no_wait_either() {
	assert_eq!(date(&Utc::now().format(FIXDATE).to_string()), None);
}

#[test]
fn a_wait_naming_no_time_at_all_leaves_the_unsaid_ladder_to_say_it() {
	assert_eq!(asked("0"), None);
	assert_eq!(Taken::none().wait(asked("0")), unsaid(0));
}

#[test]
fn a_date_far_past_the_longest_wait_is_given_up_on_rather_than_sat_through() {
	let at = Utc::now() + chrono::TimeDelta::hours(1);

	let read = asked(&at.format(FIXDATE).to_string()).expect("a date names a wait");

	assert!(too_long(read));
}

#[test]
fn a_retry_after_that_is_neither_seconds_nor_a_date_names_no_wait_at_all() {
	assert_eq!(asked("soon"), None);
	assert_eq!(asked(""), None);
}

#[test]
fn no_wait_holds_a_host_for_longer_than_this_run_would_sit_through_itself() {
	assert_eq!(held(Duration::from_secs(30)), Duration::from_secs(30));
	assert_eq!(held(sit_through(LONGEST_WAIT)), sit_through(LONGEST_WAIT));
	assert_eq!(held(Duration::from_secs(3600)), sit_through(LONGEST_WAIT));
}

#[test]
fn a_wait_a_service_names_is_sat_through_a_moment_past_what_it_asked_for() {
	assert_eq!(
		sit_through(Duration::from_secs(30)),
		Duration::from_secs(31)
	);
}

#[test]
fn the_longest_wait_a_run_accepts_is_judged_on_what_was_asked_not_on_the_margin() {
	assert!(!too_long(LONGEST_WAIT));
	assert_eq!(sit_through(LONGEST_WAIT), LONGEST_WAIT + MARGIN);
}

#[test]
fn each_wait_taken_moves_the_ladder_one_rung_along() {
	let mut taken = Taken::none();

	assert_eq!(taken.wait(None), unsaid(0));

	taken.took();

	assert_eq!(taken.wait(None), unsaid(1));

	taken.took();

	assert_eq!(taken.wait(None), unsaid(2));
}

#[test]
fn a_service_naming_the_same_short_wait_over_and_over_is_still_backed_off_from() {
	let mut taken = Taken::none();
	let named = Some(Duration::from_secs(1));

	assert_eq!(taken.wait(named), sit_through(Duration::from_secs(1)));

	taken.took();

	assert_eq!(taken.wait(named), unsaid(1));

	taken.took();

	assert_eq!(taken.wait(named), unsaid(2));
}

#[test]
fn every_retry_counts_against_the_budget() {
	let mut taken = Taken::none();

	for _ in 0..RETRY {
		assert!(taken.left());
		taken.took();
	}

	assert!(!taken.left());
}

#[test]
fn a_wait_a_service_names_is_taken_whole_while_it_stands_over_the_ladder() {
	let mut taken = Taken::none();

	taken.took();

	assert_eq!(
		taken.wait(Some(Duration::from_secs(30))),
		sit_through(Duration::from_secs(30))
	);
}

#[test]
fn the_first_wait_a_service_names_none_for_is_the_unsaid_one() {
	assert_eq!(unsaid(0), UNSAID_WAIT);
}

#[test]
fn each_unsaid_wait_doubles_the_one_taken_before_it() {
	assert_eq!(unsaid(1), UNSAID_WAIT * 2);
	assert_eq!(unsaid(2), UNSAID_WAIT * 4);
	assert_eq!(unsaid(3), UNSAID_WAIT * 8);
}

#[test]
fn every_unsaid_wait_a_run_can_reach_stays_within_what_it_sits_through() {
	for taken in 0..=RETRY {
		assert!(!too_long(unsaid(taken)), "unsaid({taken}) is given up on");
	}
}

#[test]
fn a_wait_past_the_longest_one_is_given_up_on_rather_than_knocked_on_early() {
	assert!(too_long(Duration::from_secs(90)));
	assert!(too_long(LONGEST_WAIT + Duration::from_secs(1)));
}

#[test]
fn a_wait_the_run_can_sit_through_is_waited_out() {
	assert!(!too_long(LONGEST_WAIT));
	assert!(!too_long(Duration::from_secs(30)));
	assert!(!too_long(UNSAID_WAIT));
}

#[test]
fn the_retry_after_musicbrainz_sends_is_read_before_the_reset_listenbrainz_sends() {
	let mut headers = HeaderMap::new();
	headers.append(RETRY_AFTER, HeaderValue::from_static("11"));
	headers.append(RESET_IN, HeaderValue::from_static("22"));

	assert_eq!(said(&headers), Some("11"));
}

#[test]
fn the_reset_listenbrainz_sends_is_read_when_no_retry_after_stands() {
	let mut headers = HeaderMap::new();
	headers.append(RESET_IN, HeaderValue::from_static("22"));

	assert_eq!(said(&headers), Some("22"));
}

#[test]
fn a_throttling_naming_no_header_at_all_names_no_wait() {
	assert_eq!(said(&HeaderMap::new()), None);
}

#[test]
fn the_error_a_wait_past_the_longest_one_builds_says_the_run_gave_up() {
	let e = gave_up_on(
		"failed to submit rating",
		GaveUp::AskedForLonger(Duration::from_secs(90)),
	);

	assert!(gave_up(&e));
}

#[test]
fn the_error_a_throttling_outliving_every_retry_builds_says_the_run_gave_up() {
	let e = gave_up_on(
		"failed to submit rating",
		GaveUp::StillThrottled(StatusCode::SERVICE_UNAVAILABLE),
	);

	assert!(gave_up(&e));
}

#[test]
fn a_failure_that_is_no_throttling_does_not_say_the_run_gave_up() {
	let e = miette!("failed to submit rating");

	assert!(!gave_up(&e));
}

#[test]
fn the_gave_up_failure_still_says_what_to_do() {
	let reason = GaveUp::StillThrottled(StatusCode::TOO_MANY_REQUESTS);
	let hint = reason.hint();
	let said = format!("{:?}", gave_up_on("failed to submit rating", reason));

	assert!(said.contains("failed to submit rating"), "{said}");
	assert!(said.contains(&hint), "{said}");
	assert!(said.contains("throttled"), "{said}");
}

#[test]
fn a_giving_up_is_still_read_under_a_failure_that_wraps_it() {
	let e = gave_up_on(
		"throttled",
		GaveUp::StillThrottled(StatusCode::TOO_MANY_REQUESTS),
	)
	.wrap_err("failed to submit rating");

	assert!(gave_up(&e));
}
