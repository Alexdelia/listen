use async_std::task::block_on;
use listen_agent::test_support::Answer;
use musicbrainz_rs::entity::artist::Artist;

use crate::{
	endpoint::test_support::Local,
	recommend::listen_count::{
		artist::{artist, confirmed},
		test_support::{ARTIST, artist as artist_answer, client_on},
	},
};

const RECORDING: &str = r#"{"id":"beff21d3-88c7-4ee0-8b7a-40b6db22c6d7","title":"a title"}"#;
const OTHER: &str = "3c6e1d4d-7d2c-4b66-a7ef-8d8a5fa3d9b1";

#[test]
fn an_entity_under_the_asked_mbid_is_confirmed() {
	let artist = Artist {
		id: ARTIST.to_owned(),
		name: "Pendulum".to_owned(),
		..Default::default()
	};

	assert!(confirmed(&artist.id, ARTIST));
}

#[test]
fn a_musicbrainz_error_payload_confirms_nothing() {
	assert!(!confirmed(&Artist::default().id, ARTIST));
	assert!(!confirmed("", ARTIST));
}

#[test]
fn an_artist_is_read_from_musicbrainz_under_its_mbid() {
	let local = Local::in_turn(vec![artist_answer(ARTIST, "Pendulum")]);

	let found = block_on(artist(&client_on(&local), ARTIST)).expect("an artist");

	assert_eq!(found.name, "Pendulum");
	assert_eq!(local.server.path_list().len(), 1);
	assert!(local.server.path_list()[0].starts_with(&format!("/ws/2/artist/{ARTIST}")));
}

#[test]
fn an_mbid_musicbrainz_knows_as_a_recording_is_said_to_be_no_artist() {
	let local = Local::in_turn(vec![
		Answer::new(404, b"{\"error\":\"Not Found\"}"),
		Answer::new(200, RECORDING.as_bytes()),
	]);

	let error = block_on(artist(&client_on(&local), ARTIST)).expect_err("a recording is no artist");

	assert_eq!(
		error.to_string(),
		format!("{ARTIST} is a recording, not an artist")
	);
	assert_eq!(
		error.help().map(|help| help.to_string()),
		Some("listenbrainz only recommends by listen count for an artist mbid".to_owned())
	);
	assert!(local.server.path_list()[1].starts_with(&format!("/ws/2/recording/{ARTIST}")));
}

#[test]
fn an_mbid_musicbrainz_does_not_know_is_no_artist() {
	let local = Local::in_turn(vec![
		Answer::new(404, b"{\"error\":\"Not Found\"}"),
		Answer::new(404, b"{\"error\":\"Not Found\"}"),
	]);

	let error = block_on(artist(&client_on(&local), ARTIST)).expect_err("an unknown mbid");

	assert_eq!(error.to_string(), format!("no artist under {ARTIST}"));
}

#[test]
fn an_artist_answer_that_is_not_json_fails_the_artist_fetch() {
	let local = Local::in_turn(vec![
		Answer::new(200, b"not json"),
		Answer::new(404, b"{\"error\":\"Not Found\"}"),
	]);

	let error = block_on(artist(&client_on(&local), ARTIST)).expect_err("a broken answer");

	assert!(
		error
			.to_string()
			.starts_with(&format!("failed to fetch artist {ARTIST}\n")),
		"{error}"
	);
}

#[test]
fn an_artist_answered_under_another_mbid_is_no_artist() {
	let local = Local::in_turn(vec![
		artist_answer(OTHER, "Somebody"),
		Answer::new(404, b"{\"error\":\"Not Found\"}"),
	]);

	let error = block_on(artist(&client_on(&local), ARTIST)).expect_err("another artist");

	assert_eq!(error.to_string(), format!("no artist under {ARTIST}"));
}

#[test]
fn a_recording_answered_under_another_mbid_does_not_make_it_a_recording() {
	let local = Local::in_turn(vec![
		Answer::new(200, b"not json"),
		Answer::new(
			200,
			format!(r#"{{"id":"{OTHER}","title":"a title"}}"#).as_bytes(),
		),
	]);

	let error = block_on(artist(&client_on(&local), ARTIST)).expect_err("another recording");

	assert!(
		error
			.to_string()
			.starts_with(&format!("failed to fetch artist {ARTIST}\n")),
		"{error}"
	);
}
