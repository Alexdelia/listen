use std::collections::HashMap;

use async_std::task::block_on;
use chrono::NaiveDate;
use listen_agent::test_support::Answer;

use crate::{
	declaration::Source,
	endpoint::test_support::Local,
	recommend::listen_count::{
		browse::browse,
		test_support::{ARTIST, browse as browse_answer, client_on},
	},
};

const FIRST: &str = "5ecaf4e8-c19d-4756-b697-20b8478b0c8c";
const SECOND: &str = "aaaaaaaa-c19d-4756-b697-20b8478b0c8c";

fn source(text: &str) -> Source {
	text.parse().expect("a uuid")
}

#[test]
fn every_recording_of_the_artist_is_listed_with_its_release_date() {
	let local = Local::in_turn(vec![browse_answer(
		2,
		&[(FIRST, Some("2008-05-09")), (SECOND, None)],
	)]);

	let browsed = block_on(browse(&client_on(&local), ARTIST, "Pendulum")).expect("a page");

	assert_eq!(browsed.recording, [source(FIRST), source(SECOND)]);
	assert_eq!(
		browsed.released.get(&source(FIRST)),
		NaiveDate::from_ymd_opt(2008, 5, 9).as_ref()
	);
	assert_eq!(browsed.released.len(), 1);
}

#[test]
fn a_recording_without_a_uuid_is_left_out() {
	let local = Local::in_turn(vec![browse_answer(
		2,
		&[("not-a-uuid", None), (FIRST, None)],
	)]);

	let browsed = block_on(browse(&client_on(&local), ARTIST, "Pendulum")).expect("a page");

	assert_eq!(browsed.recording, [source(FIRST)]);
}

#[test]
fn a_recording_with_an_impossible_release_date_has_no_release_date() {
	let local = Local::in_turn(vec![browse_answer(1, &[(FIRST, Some("2008-13-42"))])]);

	let browsed = block_on(browse(&client_on(&local), ARTIST, "Pendulum")).expect("a page");

	assert_eq!(browsed.recording, [source(FIRST)]);
	assert_eq!(browsed.released, HashMap::new());
}

#[test]
fn the_browse_goes_on_a_hundred_recording_at_a_time_until_the_count_is_reached() {
	let local = Local::in_turn(vec![
		browse_answer(150, &[(FIRST, None)]),
		browse_answer(150, &[(SECOND, None)]),
	]);

	let browsed = block_on(browse(&client_on(&local), ARTIST, "Pendulum")).expect("two pages");

	assert_eq!(browsed.recording, [source(FIRST), source(SECOND)]);
	let path = local.server.path_list();
	assert_eq!(path.len(), 2);
	assert!(
		path[0].contains("limit=100") && path[0].contains("offset=0"),
		"{}",
		path[0]
	);
	assert!(
		path[1].contains("limit=100") && path[1].contains("offset=100"),
		"{}",
		path[1]
	);
}

#[test]
fn an_empty_page_ends_the_browse_whatever_the_count_says() {
	let local = Local::in_turn(vec![browse_answer(500, &[])]);

	let browsed = block_on(browse(&client_on(&local), ARTIST, "Pendulum")).expect("a page");

	assert_eq!(browsed.recording, Vec::<Source>::new());
	assert_eq!(local.server.path_list().len(), 1);
}

#[test]
fn a_page_musicbrainz_refuses_says_whose_recordings_were_browsed() {
	let local = Local::in_turn(vec![Answer::new(404, b"{\"error\":\"Not Found\"}")]);

	let error = block_on(browse(&client_on(&local), ARTIST, "Pendulum"))
		.err()
		.expect("a 404 is an error");

	assert!(
		error
			.to_string()
			.starts_with("failed to browse the recordings of Pendulum\n"),
		"{error}"
	);
}
