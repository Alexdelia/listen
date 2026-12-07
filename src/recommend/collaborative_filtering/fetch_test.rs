use listen_agent::test_support::Answer;

use crate::{endpoint::test_support::Local, recommend::collaborative_filtering::fetch::recording};

#[test]
fn a_page_is_asked_for_by_count_and_offset() {
	let local = Local::in_turn(vec![Answer::new(200, b"page")]);

	let body = recording(&local.remote(), "rob", 100).expect("a 200 answer");

	assert_eq!(body, "page");
	assert_eq!(
		local.server.path_list(),
		["/1/cf/recommendation/user/rob/recording?count=50&offset=100"]
	);
}

#[test]
fn a_user_without_a_computed_recommendation_is_told_to_come_back_later() {
	let local = Local::in_turn(vec![Answer::new(204, b"")]);

	let error = recording(&local.remote(), "rob", 0).expect_err("a 204 is no recommendation");

	assert_eq!(error.to_string(), "no recommendation computed for rob");
	assert_eq!(
		error.help().map(|help| help.to_string()),
		Some("recommendations are computed periodically, come back later".to_owned())
	);
}

#[test]
fn a_refused_page_says_which_user_it_was_for() {
	let local = Local::in_turn(vec![Answer::new(404, b"no such user")]);

	let error = recording(&local.remote(), "rob", 0).expect_err("a 404 is an error");

	assert_eq!(
		error.to_string(),
		"failed to fetch recommendation for rob\n404 Not Found\nno such user"
	);
}
