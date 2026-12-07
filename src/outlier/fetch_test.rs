use console::strip_ansi_codes;
use listen_agent::test_support::Answer;

use crate::{
	declaration::Source,
	endpoint::test_support::Local,
	outlier::{
		fetch::listen_count,
		test_support::{listen_stat, recording},
	},
	world::test_support::Refusing,
};

const FIRST: &str = "5ecaf4e8-c19d-4756-b697-20b8478b0c8c";
const SECOND: &str = "aaaaaaaa-c19d-4756-b697-20b8478b0c8c";

fn source(mbid: &str) -> Source {
	mbid.parse().unwrap()
}

#[test]
fn a_page_is_asked_for_the_all_time_range_a_thousand_at_a_time_from_the_first_recording() {
	let local = Local::in_turn(vec![listen_stat(0, &[])]);

	let count = listen_count(&local.remote(), &mut Vec::new(), "rob").unwrap();

	assert!(count.is_empty());
	assert_eq!(
		local.server.path_list(),
		["/1/stats/user/rob/recordings?range=all_time&count=1000&offset=0"]
	);
	assert_eq!(local.server.method_list(), ["GET"]);
}

#[test]
fn every_recording_comes_back_with_its_count_track_and_artist() {
	let local = Local::in_turn(vec![listen_stat(
		2,
		&[
			recording(Some(FIRST), 7, "Fairy Dance", "UNDEAD CORPORATION"),
			recording(Some(SECOND), 1, "Hurt", "Johnny Cash"),
		],
	)]);

	let count = listen_count(&local.remote(), &mut Vec::new(), "rob").unwrap();

	assert_eq!(count.len(), 2);
	let first = &count[&source(FIRST)];
	assert_eq!(first.count, 7);
	assert_eq!(first.track, "Fairy Dance");
	assert_eq!(first.artist, "UNDEAD CORPORATION");
	assert_eq!(count[&source(SECOND)].count, 1);
}

#[test]
fn the_pages_are_asked_one_after_the_other_until_the_total_is_reached() {
	let local = Local::in_turn(vec![
		listen_stat(
			3,
			&[
				recording(Some(FIRST), 7, "a", "b"),
				recording(Some(SECOND), 1, "c", "d"),
			],
		),
		listen_stat(
			3,
			&[recording(
				Some("bbbbbbbb-c19d-4756-b697-20b8478b0c8c"),
				4,
				"e",
				"f",
			)],
		),
	]);

	let count = listen_count(&local.remote(), &mut Vec::new(), "rob").unwrap();

	assert_eq!(count.len(), 3);
	assert_eq!(
		local.server.path_list(),
		[
			"/1/stats/user/rob/recordings?range=all_time&count=1000&offset=0",
			"/1/stats/user/rob/recordings?range=all_time&count=1000&offset=2",
		]
	);
}

#[test]
fn a_recording_without_an_mbid_is_left_out() {
	let local = Local::in_turn(vec![listen_stat(
		2,
		&[
			recording(None, 7, "Fairy Dance", "UNDEAD CORPORATION"),
			recording(Some(FIRST), 1, "Hurt", "Johnny Cash"),
		],
	)]);

	let count = listen_count(&local.remote(), &mut Vec::new(), "rob").unwrap();

	assert_eq!(count.len(), 1);
	assert!(count.contains_key(&source(FIRST)));
}

#[test]
fn a_recording_the_server_names_nothing_of_is_kept_with_empty_names() {
	let local = Local::in_turn(vec![Answer::new(
		200,
		format!(
			"{{\"payload\":{{\"count\":1,\"total_recording_count\":1,\"recordings\":[{{\"recording_mbid\":\"{FIRST}\",\"listen_count\":2}}]}}}}"
		)
		.as_bytes(),
	)]);

	let count = listen_count(&local.remote(), &mut Vec::new(), "rob").unwrap();

	let listen = &count[&source(FIRST)];
	assert_eq!(
		(listen.count, listen.track.as_str(), listen.artist.as_str()),
		(2, "", "")
	);
}

#[test]
fn a_listing_the_server_cuts_short_says_how_far_it_reached_on_err() {
	let local = Local::in_turn(vec![
		listen_stat(5, &[recording(Some(FIRST), 7, "a", "b")]),
		listen_stat(5, &[]),
	]);
	let mut err = Vec::new();

	let count = listen_count(&local.remote(), &mut err, "rob").unwrap();

	assert_eq!(count.len(), 1);
	assert_eq!(
		strip_ansi_codes(&String::from_utf8(err).unwrap()),
		"listenbrainz caps at top 1/5 recording: the tail shows 0 listen\n\n"
	);
}

#[test]
fn a_complete_listing_says_nothing_on_err() {
	let local = Local::in_turn(vec![listen_stat(1, &[recording(Some(FIRST), 7, "a", "b")])]);
	let mut err = Vec::new();

	let count = listen_count(&local.remote(), &mut err, "rob").unwrap();

	assert_eq!(count.len(), 1);
	assert_eq!(err, b"");
}

#[test]
fn an_err_that_refuses_stops_the_cap_warning() {
	let local = Local::in_turn(vec![listen_stat(5, &[])]);

	let error = listen_count(&local.remote(), &mut Refusing, "rob")
		.err()
		.unwrap();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn an_empty_answer_says_the_stats_are_not_computed_yet() {
	let local = Local::in_turn(vec![Answer::new(200, b"  ")]);

	let error = listen_count(&local.remote(), &mut Vec::new(), "rob")
		.err()
		.unwrap();

	assert_eq!(
		error.to_string(),
		"listenbrainz has no computed listen stats for rob"
	);
}

#[test]
fn an_answer_that_is_not_the_stats_names_the_user_and_the_parse_error() {
	let local = Local::in_turn(vec![Answer::new(200, b"{\"payload\":1}")]);

	let error = listen_count(&local.remote(), &mut Vec::new(), "rob")
		.err()
		.unwrap();

	assert!(
		error
			.to_string()
			.starts_with("failed to parse listen stats for rob\n"),
		"{error}"
	);
}

#[test]
fn a_refused_request_says_it_was_for_the_stats_of_the_user() {
	let local = Local::in_turn(vec![Answer::new(404, b"no such user")]);

	let error = listen_count(&local.remote(), &mut Vec::new(), "rob")
		.err()
		.unwrap();

	assert_eq!(
		error.to_string(),
		"failed to fetch listen stats for rob\n404 Not Found\nno such user"
	);
}
