use std::time::Duration;

use listen_agent::test_support::Answer;

use crate::{
	endpoint::{Endpoint, Remote, test_support::Local},
	meta_brainz::gave_up,
	music_brainz::auth::{
		Client,
		token::{Refresh, exchange, refresh},
	},
};

const GRANTED: &[u8] =
	br#"{"access_token":"A","refresh_token":"R","expires_in":3600,"token_type":"Bearer"}"#;

fn client() -> Client {
	Client {
		id: String::from("id"),
		secret: String::from("secret"),
	}
}

fn answering(status: u16, body: &[u8]) -> Local {
	Local::in_turn(vec![Answer::new(status, body)])
}

#[test]
fn the_code_a_user_pasted_is_exchanged_for_a_token_at_the_oauth_endpoint() {
	let local = answering(200, GRANTED);

	let token = exchange(&local.remote(), &client(), "the-code").expect("a token");

	assert_eq!(token.access, "A");
	assert_eq!(token.refresh.as_deref(), Some("R"));
	assert_eq!(token.lasts, Some(Duration::from_secs(3600)));
	assert_eq!(local.server.path_list(), ["/oauth2/token"]);
	assert_eq!(local.server.method_list(), ["POST"]);
	assert_eq!(
		local.server.body_list(),
		[
			"grant_type=authorization_code&code=the-code&client_id=id&client_secret=secret&redirect_uri=urn%3Aietf%3Awg%3Aoauth%3A2.0%3Aoob"
		]
	);
	assert_eq!(
		local.server.received("content-type"),
		["application/x-www-form-urlencoded"]
	);
}

#[test]
fn a_token_granted_without_a_refresh_token_or_a_lifetime_holds_neither() {
	let local = answering(200, br#"{"access_token":"A"}"#);

	let token = exchange(&local.remote(), &client(), "the-code").expect("a token");

	assert_eq!(token.access, "A");
	assert_eq!(token.refresh, None);
	assert_eq!(token.lasts, None);
}

#[test]
fn a_refused_exchange_says_the_status_and_the_body() {
	let local = answering(400, br#"{"error":"invalid_grant"}"#);

	let error = exchange(&local.remote(), &client(), "the-code")
		.map(drop)
		.expect_err("a refusal is an error");

	assert_eq!(
		error.to_string(),
		"musicbrainz oauth refused the request (400 Bad Request)\n{\"error\":\"invalid_grant\"}"
	);
}

#[test]
fn an_answer_that_is_no_token_fails_to_parse() {
	let local = answering(200, b"not json");

	let error = exchange(&local.remote(), &client(), "the-code")
		.map(drop)
		.expect_err("a body that is no token is an error");

	assert!(
		error
			.to_string()
			.starts_with("failed to parse musicbrainz oauth response\n")
	);
}

#[test]
fn a_throttled_exchange_is_never_sent_twice() {
	let local = Local::in_turn(vec![
		Answer::new(429, b"").header("retry-after", "1"),
		Answer::new(200, GRANTED),
	]);

	let error = exchange(&local.remote(), &client(), "the-code")
		.map(drop)
		.expect_err("a throttled exchange gives up");

	assert!(gave_up(&error));
	assert_eq!(local.server.path_list().len(), 1);
}

#[test]
fn an_exchange_that_cannot_reach_musicbrainz_fails_under_its_own_failure() {
	let local = answering(200, GRANTED);
	let endpoint = Endpoint::pointed_at("http://127.0.0.1:1");
	let remote = Remote {
		endpoint: &endpoint,
		..local.remote()
	};

	let error = exchange(&remote, &client(), "the-code")
		.map(drop)
		.expect_err("a closed port cannot be reached");

	assert_eq!(error.to_string(), "failed to reach musicbrainz oauth");
}

#[test]
fn a_stored_refresh_token_is_exchanged_for_a_new_token() {
	let local = answering(200, GRANTED);

	let Refresh::Token(token) =
		refresh(&local.remote(), &client(), "old").expect("a refresh is answered")
	else {
		panic!("the refresh is granted");
	};

	assert_eq!(token.access, "A");
	assert_eq!(
		local.server.body_list(),
		["grant_type=refresh_token&refresh_token=old&client_id=id&client_secret=secret"]
	);
}

#[test]
fn a_refresh_token_musicbrainz_calls_an_invalid_grant_is_rejected() {
	let local = answering(400, br#"{"error":"invalid_grant"}"#);

	assert!(matches!(
		refresh(&local.remote(), &client(), "old"),
		Ok(Refresh::Rejected)
	));
}

#[test]
fn a_refresh_refused_for_any_other_reason_is_an_error() {
	let local = answering(500, br#"{"error":"server_error"}"#);

	let error = refresh(&local.remote(), &client(), "old")
		.map(drop)
		.expect_err("a refusal that is no invalid grant is an error");

	assert!(
		error
			.to_string()
			.starts_with("musicbrainz oauth refused the request (500")
	);
}

#[test]
fn a_refusal_that_is_no_json_is_not_an_invalid_grant() {
	let local = answering(400, b"nope");

	assert!(refresh(&local.remote(), &client(), "old").is_err());
}

#[test]
fn a_refresh_that_cannot_reach_musicbrainz_is_an_error() {
	let local = answering(200, GRANTED);
	let endpoint = Endpoint::pointed_at("http://127.0.0.1:1");
	let remote = Remote {
		endpoint: &endpoint,
		..local.remote()
	};

	assert!(refresh(&remote, &client(), "old").is_err());
}
