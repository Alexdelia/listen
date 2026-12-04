use std::sync::Arc;

use listen_agent::test_support::Answer;
use ureq::http::StatusCode;

use crate::{
	endpoint::test_support::Local,
	meta_brainz::{gave_up, limiter, send, send_once},
};

const FAILURE: &str = "failed to submit rating";

#[test]
fn a_request_sent_through_send_is_sent_again_when_it_is_throttled() {
	let local = Local::in_turn(vec![
		Answer::new(503, b"").header("retry-after", "1"),
		Answer::new(200, b"rated"),
	]);
	let remote = local.remote();
	let url = format!("{}/ws/2/rating", local.endpoint.musicbrainz_web);

	let answer = send(
		remote.clock,
		remote.limiter,
		&url,
		&|| remote.agent.get(&url).call(),
		FAILURE,
	)
	.expect("the second attempt is answered");

	assert_eq!(answer.status, StatusCode::OK);
	assert_eq!(answer.body, "rated");
	assert_eq!(local.server.path_list().len(), 2);
}

#[test]
fn a_request_sent_through_send_once_is_never_sent_again() {
	let local = Local::in_turn(vec![
		Answer::new(503, b"").header("retry-after", "1"),
		Answer::new(200, b"rated"),
	]);
	let remote = local.remote();
	let url = format!("{}/oauth2/token", local.endpoint.musicbrainz_web);

	let error = send_once(
		remote.clock,
		remote.limiter,
		&url,
		&|| remote.agent.get(&url).call(),
		FAILURE,
	)
	.expect_err("a throttled request that must not be sent twice gives up");

	assert!(gave_up(&error));
	assert_eq!(local.server.path_list().len(), 1);
}

#[test]
fn every_caller_shares_the_one_limiter() {
	assert!(Arc::ptr_eq(&limiter(), &limiter()));
}
