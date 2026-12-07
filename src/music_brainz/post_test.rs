use listen_agent::test_support::Answer;
use ureq::http::StatusCode;

use crate::{
	endpoint::test_support::Local,
	meta_brainz::gave_up,
	music_brainz::{post::post, post_once},
};

const FAILURE: &str = "failed to submit rating";

#[test]
fn a_post_sends_what_the_caller_built_on_the_request_it_was_handed() {
	let local = Local::in_turn(vec![Answer::new(200, b"rated")]);
	let url = format!("{}/ws/2/rating", local.endpoint.musicbrainz_web);

	let sent = post(
		&local.remote(),
		&url,
		&|request| request.header("x-built", "yes").send("payload"),
		FAILURE,
	)
	.expect("a 200 answer");

	assert_eq!(sent.status, StatusCode::OK);
	assert_eq!(sent.body, "rated");
	assert_eq!(local.server.method_list(), ["POST"]);
	assert_eq!(local.server.body_list(), ["payload"]);
	assert_eq!(local.server.received("x-built"), ["yes"]);
}

#[test]
fn a_post_throttled_once_is_sent_again() {
	let local = Local::in_turn(vec![
		Answer::new(503, b"").header("retry-after", "1"),
		Answer::new(200, b"rated"),
	]);
	let url = format!("{}/ws/2/rating", local.endpoint.musicbrainz_web);

	let sent = post(
		&local.remote(),
		&url,
		&|request| request.send("payload"),
		FAILURE,
	)
	.expect("the second attempt is answered");

	assert_eq!(sent.body, "rated");
	assert_eq!(local.server.body_list(), ["payload", "payload"]);
}

#[test]
fn a_post_once_throttled_is_never_sent_again() {
	let local = Local::in_turn(vec![
		Answer::new(503, b"").header("retry-after", "1"),
		Answer::new(200, b"rated"),
	]);
	let url = format!("{}/oauth2/token", local.endpoint.musicbrainz_web);

	let error = post_once(
		&local.remote(),
		&url,
		&|request| request.send("payload"),
		FAILURE,
	)
	.expect_err("a throttled post that must not be sent twice gives up");

	assert!(gave_up(&error));
	assert_eq!(local.server.body_list(), ["payload"]);
}

#[test]
fn a_post_once_answered_is_handed_back_whatever_its_status() {
	let local = Local::in_turn(vec![Answer::new(400, b"refused")]);
	let url = format!("{}/oauth2/token", local.endpoint.musicbrainz_web);

	let sent = post_once(
		&local.remote(),
		&url,
		&|request| request.send("payload"),
		FAILURE,
	)
	.expect("a 400 is an answer");

	assert_eq!(sent.status, StatusCode::BAD_REQUEST);
	assert_eq!(sent.body, "refused");
}
