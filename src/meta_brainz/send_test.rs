use std::{
	cell::Cell,
	time::{Duration, SystemTime},
};

use listen_agent::test_support::Answer;
use listen_clock::test_support::Manual;
use ureq::{
	Body,
	http::{Response, StatusCode},
};

use crate::{
	endpoint::test_support::Local,
	meta_brainz::{
		Sent,
		gave_up::gave_up,
		send::{Resend, sent, throttled},
		test_support::permissive,
	},
};

const CLOSED_PORT_URL: &str = "http://127.0.0.1:1/";

fn throttling(wait: &str) -> Response<Body> {
	Response::builder()
		.status(StatusCode::TOO_MANY_REQUESTS)
		.header("retry-after", wait)
		.body(Body::builder().data(""))
		.expect("a throttling response is well formed")
}

fn answered() -> Response<Body> {
	Response::builder()
		.status(StatusCode::OK)
		.body(Body::builder().data("answered"))
		.expect("an answered response is well formed")
}

fn said(error: &miette::Report) -> String {
	error
		.chain()
		.map(ToString::to_string)
		.collect::<Vec<_>>()
		.join("\n")
}

fn through(local: &Local, resend: Resend) -> miette::Result<Sent> {
	let remote = local.remote();
	let url = format!("{}/ws/2/rating", local.endpoint.musicbrainz_web);

	sent(
		remote.clock,
		remote.limiter,
		&url,
		&|| remote.agent.get(&url).call(),
		"failed to submit rating",
		resend,
	)
}

#[test]
fn a_request_that_must_not_be_sent_twice_is_left_at_one_attempt_when_it_is_throttled() {
	let clock = Manual::at(SystemTime::UNIX_EPOCH);
	let taken = Cell::new(0_u32);

	let error = sent(
		&clock,
		&permissive(),
		"https://not.sent.again.test/oauth2/token",
		&|| {
			taken.set(taken.get().saturating_add(1));

			Ok(throttling("1"))
		},
		"failed to reach musicbrainz oauth",
		Resend::Never,
	)
	.expect_err("a throttled request that must not be sent twice gives up");

	assert_eq!(taken.get(), 1_u32);
	assert!(gave_up(&error));
	assert_eq!(clock.slept(), Vec::new());
}

#[test]
fn a_request_that_can_be_sent_again_is_sent_again_once_the_wait_is_out() {
	let clock = Manual::at(SystemTime::UNIX_EPOCH);
	let taken = Cell::new(0_u32);

	let answer = sent(
		&clock,
		&permissive(),
		"https://sent.again.test/ws/2/rating",
		&|| {
			taken.set(taken.get().saturating_add(1));

			Ok(if taken.get() == 1_u32 {
				throttling("0")
			} else {
				answered()
			})
		},
		"failed to submit rating",
		Resend::Safe,
	)
	.expect("the attempt made once the wait is out is answered");

	assert_eq!(taken.get(), 2_u32);
	assert_eq!(answer.status, StatusCode::OK);
	assert_eq!(answer.body, "answered");
	assert_eq!(clock.slept(), [Duration::from_secs(2)]);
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
fn a_throttled_request_waits_the_seconds_the_service_named_then_is_answered() {
	let local = Local::in_turn(vec![
		Answer::new(429, b"").header("retry-after", "5"),
		Answer::new(200, b"rated"),
	]);

	let answer = through(&local, Resend::Safe).expect("the second attempt is answered");

	assert_eq!(answer.status, StatusCode::OK);
	assert_eq!(answer.body, "rated");
	assert_eq!(local.clock.slept(), [Duration::from_secs(6)]);
	assert_eq!(local.server.path_list(), ["/ws/2/rating", "/ws/2/rating"]);
}

#[test]
fn a_throttled_request_waits_the_date_the_service_named_against_the_clock_it_runs_on() {
	let local = Local::in_turn(vec![
		Answer::new(503, b"").header("retry-after", "Thu, 01 Jan 1970 00:00:10 GMT"),
		Answer::new(200, b"rated"),
	]);

	let answer = through(&local, Resend::Safe).expect("the second attempt is answered");

	assert_eq!(answer.body, "rated");
	assert_eq!(local.clock.slept(), [Duration::from_secs(11)]);
}

#[test]
fn a_throttled_request_waits_the_reset_listenbrainz_names() {
	let local = Local::in_turn(vec![
		Answer::new(429, b"").header("x-ratelimit-reset-in", "3"),
		Answer::new(200, b"rated"),
	]);

	let answer = through(&local, Resend::Safe).expect("the second attempt is answered");

	assert_eq!(answer.body, "rated");
	assert_eq!(local.clock.slept(), [Duration::from_secs(4)]);
}

#[test]
fn a_wait_longer_than_the_longest_one_is_given_up_on_after_one_attempt() {
	let local = Local::in_turn(vec![Answer::new(429, b"").header("retry-after", "90")]);

	let error = through(&local, Resend::Safe).expect_err("a long wait is given up on");

	assert!(gave_up(&error));
	assert!(format!("{error:?}").contains("run it again in 90s"));
	assert_eq!(local.server.path_list().len(), 1);
	assert_eq!(local.clock.slept(), Vec::new());
}

#[test]
fn a_request_not_to_be_sent_twice_is_given_up_on_after_one_attempt() {
	let local = Local::in_turn(vec![Answer::new(503, b"")]);

	let error = through(&local, Resend::Never).expect_err("a throttled request is not sent again");

	assert!(gave_up(&error));
	assert!(said(&error).contains("not one to send twice"));
	assert_eq!(local.server.path_list().len(), 1);
}

#[test]
fn a_service_throttling_through_every_retry_is_given_up_on_after_the_ladder() {
	let local = Local::in_turn(vec![
		Answer::new(503, b""),
		Answer::new(503, b""),
		Answer::new(503, b""),
		Answer::new(503, b""),
		Answer::new(503, b""),
	]);

	let error = through(&local, Resend::Safe).expect_err("every retry is throttled");

	assert!(gave_up(&error));
	assert!(said(&error).contains("through every one of the 4 retries"));
	assert_eq!(local.server.path_list().len(), 5);
	assert_eq!(local.clock.slept(), [2, 4, 8, 16].map(Duration::from_secs));
}

#[test]
fn an_answer_that_is_no_throttling_is_handed_back_whatever_its_status() {
	let local = Local::in_turn(vec![Answer::new(404, b"missing")]);

	let answer = through(&local, Resend::Safe).expect("a 404 is an answer");

	assert_eq!(answer.status, StatusCode::NOT_FOUND);
	assert_eq!(answer.body, "missing");
	assert_eq!(local.clock.slept(), Vec::new());
}

#[test]
fn a_request_that_cannot_reach_the_service_fails_under_the_failure_it_was_given() {
	let local = Local::in_turn(Vec::new());

	let error = sent(
		local.clock.as_ref(),
		&local.limiter,
		CLOSED_PORT_URL,
		&|| local.agent.get(CLOSED_PORT_URL).call(),
		"failed to submit rating",
		Resend::Safe,
	)
	.expect_err("a closed port cannot be reached");

	assert_eq!(error.to_string(), "failed to submit rating");
	assert!(!gave_up(&error));
}

#[test]
fn a_body_that_cannot_be_read_fails_under_the_failure_it_was_given() {
	let local = Local::in_turn(vec![Answer::new(200, &[0xff, 0xfe])]);

	let error = through(&local, Resend::Safe).expect_err("a body of no text cannot be read");

	assert_eq!(error.to_string(), "failed to submit rating");
}
