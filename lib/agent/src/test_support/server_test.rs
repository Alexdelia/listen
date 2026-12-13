use std::{fs, path::Path, sync::Arc, time::SystemTime};

use listen_clock::test_support::Manual;
use ureq::{Agent, Body, http::Response};

use crate::{
	http_agent::{agent_on, status_kept_agent_on},
	test_support::{Answer, Server},
};

const BODY: [u8; 4] = [0x28, 0xb5, 0x2f, 0xfd];

fn erroring() -> Agent {
	agent_on(Arc::new(Manual::at(SystemTime::UNIX_EPOCH)))
}

fn status_kept() -> Agent {
	status_kept_agent_on(Arc::new(Manual::at(SystemTime::UNIX_EPOCH)))
}

fn answering(body: &[u8]) -> Server {
	Server::answering(200, body).expect("a loopback port")
}

#[test]
fn a_binary_body_is_answered_byte_for_byte() {
	let server = answering(&BODY);

	let mut response = erroring().get(&server.url()).call().expect("a 200 answer");

	assert_eq!(
		response.body_mut().read_to_vec().expect("a body"),
		BODY.to_vec()
	);
}

#[test]
fn every_path_asked_is_recorded_in_the_order_it_was_asked() {
	let server = answering(b"ok");

	for path in ["first/one", "second", "first/one"] {
		drop(
			erroring()
				.get(&format!("{}/{path}", server.origin()))
				.call()
				.expect("a 200 answer"),
		);
	}

	assert_eq!(server.path_list(), ["/first/one", "/second", "/first/one"]);
}

#[test]
fn the_origin_is_the_url_without_its_closing_slash() {
	let server = answering(b"ok");

	assert_eq!(format!("{}/", server.origin()), server.url());
	assert!(server.origin().starts_with("http://127.0.0.1:"));
}

#[test]
fn a_printed_server_names_where_it_listens() {
	let server = answering(b"ok");

	assert_eq!(
		format!("{server:?}"),
		format!("Server {{ origin: {:?}, .. }}", server.origin())
	);
}

fn status_and_body(response: &mut Response<Body>) -> (u16, String) {
	(
		response.status().as_u16(),
		response.body_mut().read_to_string().expect("a body"),
	)
}

fn status_kept_get(server: &Server) -> Response<Body> {
	status_kept().get(&server.url()).call().expect("an answer")
}

#[test]
fn each_request_is_answered_with_the_next_answer_in_turn() {
	let server = Server::in_turn(vec![
		Answer::new(429, b"slow down"),
		Answer::new(200, b"ok"),
	])
	.expect("a loopback port");

	assert_eq!(
		status_and_body(&mut status_kept_get(&server)),
		(429, String::from("slow down"))
	);
	assert_eq!(
		status_and_body(&mut status_kept_get(&server)),
		(200, String::from("ok"))
	);
}

#[test]
fn a_request_past_the_last_answer_in_turn_is_answered_with_a_server_error() {
	let server = Server::in_turn(vec![Answer::new(200, b"ok")]).expect("a loopback port");

	drop(status_kept_get(&server));

	assert_eq!(
		status_and_body(&mut status_kept_get(&server)),
		(500, String::from("no answer left"))
	);
}

#[test]
fn an_answer_carries_the_headers_it_was_given() {
	let server = Server::in_turn(vec![
		Answer::new(429, b"")
			.header("retry-after", "7")
			.header("x-other", "kept"),
	])
	.expect("a loopback port");

	let response = status_kept_get(&server);

	assert_eq!(
		response.headers().get("retry-after").expect("a header"),
		"7"
	);
	assert_eq!(response.headers().get("x-other").expect("a header"), "kept");
}

#[test]
fn an_answer_with_a_header_that_cannot_be_sent_is_refused_by_name() {
	let error = Server::in_turn(vec![
		Answer::new(200, b"ok"),
		Answer::new(200, b"ok").header("x-bad", "bad\u{e9}"),
	])
	.expect_err("a header that cannot be sent is refused");

	assert_eq!(
		error.to_string(),
		"the answer header x-bad is not a valid header"
	);
}

#[test]
fn a_ranging_server_answers_the_file_the_path_names_a_slice_at_a_time() {
	let root = Path::new(env!("CARGO_MANIFEST_DIR"));
	let body = fs::read(root.join("Cargo.toml")).expect("the manifest");
	let server = Server::ranging(root).expect("a loopback port");

	let mut response = status_kept()
		.get(&format!("{}/some/where/Cargo.toml", server.origin()))
		.header("range", "bytes=0-9")
		.call()
		.expect("a 206 answer");

	assert_eq!(
		status_and_body(&mut response),
		(206, String::from_utf8_lossy(&body[..10]).into_owned())
	);
}

#[test]
fn a_ranging_server_answers_nothing_for_a_name_the_directory_does_not_hold() {
	let server = Server::ranging(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("a loopback port");

	let mut response = status_kept_get(&server);

	assert_eq!(status_and_body(&mut response), (404, String::new()));
}

#[test]
fn a_serving_server_answers_from_the_request_it_received() {
	let server = Server::serving(Box::new(|request| {
		request
			.headers()
			.iter()
			.find(|header| header.field.to_string().eq_ignore_ascii_case("range"))
			.map_or_else(
				|| Answer::new(200, b"whole"),
				|header| {
					Answer::new(206, header.value.as_str().as_bytes())
						.header("content-range", "bytes 0-9/10")
				},
			)
	}))
	.expect("a loopback port");

	let mut response = status_kept()
		.get(&server.url())
		.header("range", "bytes=0-9")
		.call()
		.expect("a 206 answer");

	assert_eq!(
		status_and_body(&mut response),
		(206, String::from("bytes=0-9"))
	);
	assert_eq!(server.received("range"), ["bytes=0-9"]);
}

#[test]
fn a_serving_server_answers_a_request_without_the_header_from_the_whole() {
	let server = Server::serving(Box::new(|request| {
		request
			.headers()
			.iter()
			.find(|header| header.field.to_string().eq_ignore_ascii_case("range"))
			.map_or_else(
				|| Answer::new(200, b"whole"),
				|header| {
					Answer::new(206, header.value.as_str().as_bytes())
						.header("content-range", "bytes 0-9/10")
				},
			)
	}))
	.expect("a loopback port");

	let mut response = status_kept_get(&server);

	assert_eq!(status_and_body(&mut response), (200, String::from("whole")));
}

#[test]
fn every_method_and_body_asked_is_recorded_in_the_order_it_was_asked() {
	let server = answering(b"ok");

	drop(status_kept().get(&server.url()).call().expect("an answer"));
	drop(
		status_kept()
			.post(&server.url())
			.send("payload")
			.expect("an answer"),
	);

	assert_eq!(server.method_list(), ["GET", "POST"]);
	assert_eq!(server.body_list(), ["", "payload"]);
}
