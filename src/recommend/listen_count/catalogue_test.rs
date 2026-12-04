use async_std::task::block_on;
use listen_agent::test_support::Answer;

use crate::{
	declaration::Source,
	endpoint::test_support::Local,
	recommend::listen_count::{
		catalogue::catalogue,
		test_support::{ARTIST, artist, browse, client_on},
	},
};

const FIRST: &str = "5ecaf4e8-c19d-4756-b697-20b8478b0c8c";

fn mbid() -> Source {
	ARTIST.parse().expect("a uuid")
}

#[test]
fn a_catalogue_is_the_artist_name_with_its_recordings() {
	let local = Local::in_turn(vec![
		artist(ARTIST, "Pendulum"),
		browse(1, &[(FIRST, Some("2008-05-09"))]),
	]);

	let found = block_on(catalogue(&client_on(&local), mbid())).expect("a catalogue");

	assert_eq!(found.artist, "Pendulum");
	assert_eq!(found.recording.len(), 1);
	assert_eq!(found.released.len(), 1);
}

#[test]
fn a_mbid_that_is_no_artist_has_no_catalogue() {
	let local = Local::in_turn(vec![
		Answer::new(404, b"{\"error\":\"Not Found\"}"),
		Answer::new(404, b"{\"error\":\"Not Found\"}"),
	]);

	let error = block_on(catalogue(&client_on(&local), mbid()))
		.err()
		.expect("no artist");

	assert_eq!(error.to_string(), format!("no artist under {ARTIST}"));
}

#[test]
fn an_artist_whose_recordings_cannot_be_browsed_has_no_catalogue() {
	let local = Local::in_turn(vec![
		artist(ARTIST, "Pendulum"),
		Answer::new(404, b"{\"error\":\"Not Found\"}"),
	]);

	let error = block_on(catalogue(&client_on(&local), mbid()))
		.err()
		.expect("no recording");

	assert!(
		error
			.to_string()
			.starts_with("failed to browse the recordings of Pendulum"),
		"{error}"
	);
}
