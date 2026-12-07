use std::{sync::Arc, time::SystemTime};

use listen_agent::{agent_on, test_support::Answer};
use listen_clock::test_support::Manual;

use crate::{
	endpoint::Endpoint,
	r#match::{
		redirect::{canonical, resolve},
		test_support::Bench,
	},
};

const MOVED: &[u8] = b"<link rel=\"canonical\" href=\"https://music.youtube.com/watch?v=alive\">";

#[test]
fn canonical_replacement() {
	let body = "<link rel=\"canonical\" href=\"https://music.youtube.com/watch?v=NCuUjjBt-Qs\">";

	assert_eq!(canonical(body).as_deref(), Some("NCuUjjBt-Qs"));
}

#[test]
fn no_canonical() {
	assert_eq!(canonical("<title>gone</title>"), None);
}

#[test]
fn an_unclosed_canonical_link_names_nothing() {
	assert_eq!(canonical("<link rel=\"canonical\" href=\"https://"), None);
}

#[test]
fn a_watch_page_pointing_at_another_id_names_its_replacement() {
	let bench = Bench::new(vec![Answer::new(200, MOVED)], Vec::new());
	let lookup = bench.lookup();

	let replacement = resolve(lookup.agent, lookup.endpoint, "dead").expect("the page is read");

	assert_eq!(replacement.as_deref(), Some("alive"));
	assert_eq!(bench.local.server.path_list(), ["/watch?v=dead"]);
}

#[test]
fn a_watch_page_pointing_at_itself_names_no_replacement() {
	let bench = Bench::new(vec![Answer::new(200, MOVED)], Vec::new());
	let lookup = bench.lookup();

	assert_eq!(
		resolve(lookup.agent, lookup.endpoint, "alive").expect("the page is read"),
		None
	);
}

#[test]
fn a_watch_page_that_cannot_be_fetched_is_an_error() {
	let agent = agent_on(Arc::new(Manual::at(SystemTime::UNIX_EPOCH)));
	let endpoint = Endpoint::pointed_at("http://127.0.0.1:1");

	let error = resolve(&agent, &endpoint, "dead").expect_err("a refused connection");

	assert_eq!(
		error.to_string(),
		"failed to fetch http://127.0.0.1:1/watch?v=dead"
	);
}

#[test]
fn a_watch_page_that_is_no_text_is_an_error() {
	let bench = Bench::new(vec![Answer::new(200, &[0xff, 0xfe])], Vec::new());
	let lookup = bench.lookup();

	let error =
		resolve(lookup.agent, lookup.endpoint, "dead").expect_err("bytes that are no utf-8");

	assert_eq!(
		error.to_string(),
		format!(
			"failed to read {}/watch?v=dead",
			lookup.endpoint.youtube_music
		)
	);
}

#[test]
fn a_watch_page_answered_not_found_is_an_error() {
	let bench = Bench::new(vec![Answer::new(404, MOVED)], Vec::new());
	let lookup = bench.lookup();

	let error = resolve(lookup.agent, lookup.endpoint, "dead").expect_err("a 404 status");

	assert_eq!(
		error.to_string(),
		format!(
			"failed to fetch {}/watch?v=dead",
			lookup.endpoint.youtube_music
		)
	);
}
