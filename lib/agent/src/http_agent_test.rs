use std::{
	sync::Arc,
	time::{Duration, SystemTime},
};

use listen_clock::test_support::Manual;

use crate::{
	http_agent::{agent_on, download_agent_on, status_kept_agent_on},
	identity::USER_AGENT,
	test_support::Server,
};

fn clock() -> Arc<Manual> {
	Arc::new(Manual::at(SystemTime::UNIX_EPOCH))
}

#[test]
fn an_agent_sends_the_user_agent() {
	let server = Server::answering(200, b"ok").expect("a loopback port");

	let response = agent_on(clock())
		.get(&server.url())
		.call()
		.expect("a 200 answer");

	assert_eq!(response.status(), 200);
	assert_eq!(server.received("User-Agent"), [USER_AGENT]);
}

#[test]
fn an_agent_turns_an_error_status_into_an_error() {
	let server = Server::answering(404, b"missing").expect("a loopback port");

	let error = agent_on(clock())
		.get(&server.url())
		.call()
		.expect_err("a 404 error");

	assert!(matches!(error, ureq::Error::StatusCode(404)));
}

#[test]
fn a_download_agent_bounds_connect_reads_and_response_headers() {
	let agent = download_agent_on(clock());
	let config = agent.config();

	assert_eq!(config.timeouts().connect, Some(Duration::from_secs(30)));
	assert_eq!(
		config.timeouts().recv_response,
		Some(Duration::from_secs(60))
	);
	assert_eq!(config.timeout_per_read(), Some(Duration::from_secs(60)));
	assert_eq!(config.timeouts().global, None);
}

#[test]
fn a_download_agent_hands_back_an_error_status_as_a_response() {
	let server = Server::answering(404, b"missing").expect("a loopback port");

	let response = download_agent_on(clock())
		.get(&server.url())
		.call()
		.expect("a 404 response");

	assert_eq!(response.status(), 404);
}

#[test]
fn a_download_agent_sends_the_user_agent() {
	let server = Server::answering(200, b"ok").expect("a loopback port");

	let response = download_agent_on(clock())
		.get(&server.url())
		.call()
		.expect("a 200 answer");

	assert_eq!(response.status(), 200);
	assert_eq!(server.received("User-Agent"), [USER_AGENT]);
}

#[test]
fn a_plain_agent_carries_no_timeout() {
	let agent = agent_on(clock());
	let config = agent.config();

	assert_eq!(config.timeouts().connect, None);
	assert_eq!(config.timeouts().recv_response, None);
	assert_eq!(config.timeout_per_read(), None);
}

#[test]
fn a_status_kept_agent_hands_back_an_error_status_as_a_response() {
	let server = Server::answering(404, b"missing").expect("a loopback port");

	let mut response = status_kept_agent_on(clock())
		.get(&server.url())
		.call()
		.expect("a 404 response");

	assert_eq!(response.status(), 404);
	assert_eq!(
		response.body_mut().read_to_string().expect("a body"),
		"missing"
	);
	assert_eq!(server.received("User-Agent"), [USER_AGENT]);
}
