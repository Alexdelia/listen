use listen_agent::test_support::Answer;
use serde_json::json;

use crate::{
	declaration::Source, endpoint::test_support::Local, recommend::listen_count::fetch::popularity,
};

const FIRST: &str = "5ecaf4e8-c19d-4756-b697-20b8478b0c8c";
const SECOND: &str = "aaaaaaaa-c19d-4756-b697-20b8478b0c8c";

fn source(text: &str) -> Source {
	text.parse().expect("a uuid")
}

#[test]
fn the_recordings_are_posted_as_one_json_list_of_mbid() {
	let local = Local::in_turn(vec![Answer::new(200, b"[]")]);

	let body = popularity(&local.remote(), &[source(FIRST), source(SECOND)]).expect("a 200 answer");

	assert_eq!(body, "[]");
	assert_eq!(local.server.path_list(), ["/1/popularity/recording"]);
	assert_eq!(local.server.method_list(), ["POST"]);
	assert_eq!(
		serde_json::from_str::<serde_json::Value>(&local.server.body_list()[0])
			.expect("the body is json"),
		json!({"recording_mbids": [FIRST, SECOND]})
	);
}

#[test]
fn a_refused_batch_says_how_many_recording_it_held() {
	let local = Local::in_turn(vec![Answer::new(500, b"broken")]);

	let error = popularity(&local.remote(), &[source(FIRST), source(SECOND)])
		.expect_err("a 500 is an error");

	assert_eq!(
		error.to_string(),
		"failed to fetch the popularity of 2 recording\n500 Internal Server Error\nbroken"
	);
}
