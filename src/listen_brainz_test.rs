use listen_agent::test_support::Answer;
use serde_json::json;

use crate::{
	endpoint::{Endpoint, Remote, test_support::Local},
	listen_brainz::{get, post},
};

const FAILURE: &str = "failed to read stats";

fn closed_port() -> Endpoint {
	Endpoint::pointed_at("http://127.0.0.1:1")
}

#[test]
fn a_get_reads_its_path_under_the_listenbrainz_api() {
	let local = Local::in_turn(vec![Answer::new(200, b"{\"payload\":1}")]);

	let sent = get(&local.remote(), "stats/sitewide", FAILURE).expect("a 200 answer");

	assert_eq!(sent.body, "{\"payload\":1}");
	assert_eq!(local.server.path_list(), ["/1/stats/sitewide"]);
	assert_eq!(local.server.method_list(), ["GET"]);
}

#[test]
fn a_post_sends_its_body_as_json_under_the_listenbrainz_api() {
	let local = Local::in_turn(vec![Answer::new(200, b"{}")]);

	let sent = post(
		&local.remote(),
		"explore/lb-radio",
		&json!({"prompt": "tag:rock"}),
		FAILURE,
	)
	.expect("a 200 answer");

	assert_eq!(sent.body, "{}");
	assert_eq!(local.server.path_list(), ["/1/explore/lb-radio"]);
	assert_eq!(local.server.method_list(), ["POST"]);
	assert_eq!(
		serde_json::from_str::<serde_json::Value>(&local.server.body_list()[0])
			.expect("the body is json"),
		json!({"prompt": "tag:rock"})
	);
	assert!(local.server.received("content-type")[0].starts_with("application/json"));
}

#[test]
fn a_get_answered_with_a_client_error_says_the_failure_the_status_and_the_body() {
	let local = Local::in_turn(vec![Answer::new(404, b"no such user")]);

	let error = get(&local.remote(), "stats/user", FAILURE).expect_err("a 404 is an error");

	assert_eq!(
		error.to_string(),
		"failed to read stats\n404 Not Found\nno such user"
	);
}

#[test]
fn a_post_answered_with_a_server_error_says_the_failure_the_status_and_the_body() {
	let local = Local::in_turn(vec![Answer::new(500, b"broken")]);

	let error = post(&local.remote(), "explore/lb-radio", &json!({}), FAILURE)
		.expect_err("a 500 is an error");

	assert_eq!(
		error.to_string(),
		"failed to read stats\n500 Internal Server Error\nbroken"
	);
}

#[test]
fn a_get_throttled_once_is_sent_again_and_answered() {
	let local = Local::in_turn(vec![
		Answer::new(429, b"").header("x-ratelimit-reset-in", "2"),
		Answer::new(200, b"fine"),
	]);

	let sent = get(&local.remote(), "stats/sitewide", FAILURE).expect("the second attempt");

	assert_eq!(sent.body, "fine");
	assert_eq!(local.server.path_list().len(), 2);
}

#[test]
fn a_get_that_cannot_reach_listenbrainz_fails_under_the_failure_it_was_given() {
	let local = Local::in_turn(Vec::new());
	let endpoint = closed_port();
	let remote = Remote {
		endpoint: &endpoint,
		..local.remote()
	};

	let error =
		get(&remote, "stats/sitewide", FAILURE).expect_err("a closed port cannot be reached");

	assert_eq!(error.to_string(), FAILURE);
}

#[test]
fn a_post_that_cannot_reach_listenbrainz_fails_under_the_failure_it_was_given() {
	let local = Local::in_turn(Vec::new());
	let endpoint = closed_port();
	let remote = Remote {
		endpoint: &endpoint,
		..local.remote()
	};

	let error = post(&remote, "explore/lb-radio", &json!({}), FAILURE)
		.expect_err("a closed port cannot be reached");

	assert_eq!(error.to_string(), FAILURE);
}
