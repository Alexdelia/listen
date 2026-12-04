use std::time::Duration;

use miette::miette;
use ureq::http::StatusCode;

use crate::meta_brainz::gave_up::{GaveUp, gave_up, gave_up_on};

#[test]
fn the_error_a_wait_past_the_longest_one_builds_says_the_run_gave_up() {
	let error = gave_up_on(
		"failed to submit rating",
		GaveUp::AskedForLonger(Duration::from_secs(90)),
	);

	assert!(gave_up(&error));
}

#[test]
fn the_error_a_throttling_outliving_every_retry_builds_says_the_run_gave_up() {
	let error = gave_up_on(
		"failed to submit rating",
		GaveUp::StillThrottled(StatusCode::SERVICE_UNAVAILABLE),
	);

	assert!(gave_up(&error));
}

#[test]
fn a_failure_that_is_no_throttling_does_not_say_the_run_gave_up() {
	let error = miette!("failed to submit rating");

	assert!(!gave_up(&error));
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
	let error = gave_up_on(
		"throttled",
		GaveUp::StillThrottled(StatusCode::TOO_MANY_REQUESTS),
	)
	.wrap_err("failed to submit rating");

	assert!(gave_up(&error));
}

#[test]
fn a_wait_past_the_longest_one_says_how_long_to_leave_the_service_alone() {
	let reason = GaveUp::AskedForLonger(Duration::from_secs(90));

	assert_eq!(
		reason.to_string(),
		"throttled for 90s, longer than this run waits out"
	);
	assert_eq!(
		reason.hint(),
		"the service is asking to be left alone, run it again in 90s"
	);
}

#[test]
fn a_request_not_to_be_sent_twice_says_why_it_was_not_sent_again() {
	let reason = GaveUp::NotSentAgain(StatusCode::TOO_MANY_REQUESTS);

	assert_eq!(
		reason.to_string(),
		"throttled (429 Too Many Requests), and this request is not one to send twice"
	);
	assert_eq!(
		reason.hint(),
		"the service took the request or refused it, running it again is the only way to tell"
	);
}

#[test]
fn a_throttling_outliving_every_retry_says_how_many_were_made() {
	let reason = GaveUp::StillThrottled(StatusCode::SERVICE_UNAVAILABLE);

	assert_eq!(
		reason.to_string(),
		"throttled (503 Service Unavailable) through every one of the 4 retries"
	);
	assert_eq!(
		reason.hint(),
		"the service is still refusing, run it again later"
	);
}
