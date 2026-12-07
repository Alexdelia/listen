use listen_agent::{CLIENT, test_support::Answer};

use crate::{
	endpoint::{Endpoint, test_support::Local},
	sync::{
		rate::submit::{submit, url},
		test_support::source,
	},
};

#[test]
fn the_real_rating_url_is_the_one_musicbrainz_serves() {
	assert_eq!(
		url(&Endpoint::real()),
		"https://musicbrainz.org/ws/2/rating"
	);
}

#[test]
fn every_rating_goes_in_the_body_under_the_bearer() {
	let local = Local::in_turn(vec![Answer::new(200, b"")]);

	submit(
		&local.remote(),
		"token",
		&[(source(1), 50), (source(2), 100)],
	)
	.expect("accepted");

	assert_eq!(
		local.server.path_list(),
		[format!("/ws/2/rating?client={CLIENT}")]
	);
	assert_eq!(local.server.received("authorization"), ["Bearer token"]);
	let body = &local.server.body_list()[0];
	assert!(body.contains(&format!(
		"<recording-list><recording id=\"{one}\"><user-rating>50</user-rating></recording><recording id=\"{two}\"><user-rating>100</user-rating></recording></recording-list>",
		one = source(1),
		two = source(2)
	)));
}

#[test]
fn a_refused_rating_is_an_error() {
	let local = Local::in_turn(vec![Answer::new(400, b"bad")]);

	let error =
		submit(&local.remote(), "token", &[(source(1), 50)]).expect_err("a refusal is an error");

	assert_eq!(
		error.to_string(),
		"musicbrainz refused rating submission (400 Bad Request)\nbad"
	);
}
