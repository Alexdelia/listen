use listen_agent::{CLIENT, test_support::Answer};

use crate::{
	endpoint::{Endpoint, Remote, test_support::Local},
	meta_brainz::gave_up,
	music_brainz::submit,
};

const LIST: &str = "<recording id=\"1\"><user-rating>100</user-rating></recording>";

fn rating_url(local: &Local) -> String {
	format!("{}/ws/2/rating", local.endpoint.musicbrainz_web)
}

#[test]
fn a_submission_posts_the_recording_list_as_xml_under_the_bearer_token() {
	let local = Local::in_turn(vec![Answer::new(200, b"")]);

	submit(
		&local.remote(),
		"token",
		&rating_url(&local),
		LIST,
		"rating",
	)
	.expect("accepted");

	assert_eq!(
		local.server.path_list(),
		[format!("/ws/2/rating?client={CLIENT}")]
	);
	assert_eq!(local.server.method_list(), ["POST"]);
	assert_eq!(local.server.received("authorization"), ["Bearer token"]);
	assert_eq!(
		local.server.received("content-type"),
		["application/xml; charset=utf-8"]
	);
	assert_eq!(
		local.server.body_list(),
		[format!(
			"<?xml version=\"1.0\" encoding=\"UTF-8\"?><metadata xmlns=\"http://musicbrainz.org/ns/mmd-2.0#\"><recording-list>{LIST}</recording-list></metadata>"
		)]
	);
}

#[test]
fn a_submission_musicbrainz_refuses_says_what_it_was_and_what_musicbrainz_said() {
	let local = Local::in_turn(vec![Answer::new(400, b"bad xml")]);

	let error = submit(
		&local.remote(),
		"token",
		&rating_url(&local),
		LIST,
		"rating",
	)
	.expect_err("a refusal is an error");

	assert_eq!(
		error.to_string(),
		"musicbrainz refused rating submission (400 Bad Request)\nbad xml"
	);
}

#[test]
fn a_throttled_submission_is_sent_again() {
	let local = Local::in_turn(vec![
		Answer::new(503, b"").header("retry-after", "1"),
		Answer::new(200, b""),
	]);

	submit(&local.remote(), "token", &rating_url(&local), LIST, "tag").expect("accepted");

	assert_eq!(local.server.path_list().len(), 2);
}

#[test]
fn a_submission_throttled_for_longer_than_the_run_waits_is_given_up_on() {
	let local = Local::in_turn(vec![Answer::new(429, b"").header("retry-after", "90")]);

	let error = submit(&local.remote(), "token", &rating_url(&local), LIST, "tag")
		.expect_err("a long wait is given up on");

	assert!(gave_up(&error));
}

#[test]
fn a_submission_that_cannot_reach_musicbrainz_fails_under_its_own_failure() {
	let local = Local::in_turn(Vec::new());
	let endpoint = Endpoint::pointed_at("http://127.0.0.1:1");
	let remote = Remote {
		endpoint: &endpoint,
		..local.remote()
	};

	let error = submit(
		&remote,
		"token",
		"http://127.0.0.1:1/ws/2/rating",
		LIST,
		"tag",
	)
	.expect_err("a closed port cannot be reached");

	assert_eq!(error.to_string(), "failed to submit tag");
}
