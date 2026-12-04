use std::{sync::Arc, time::SystemTime};

use async_std::task::block_on;
use listen_agent::{USER_AGENT, agent_on, test_support::Answer};
use listen_clock::test_support::Manual;
use musicbrainz_rs::{Fetch as _, MusicBrainzClient, entity::recording::Recording};

use crate::{
	endpoint::{Endpoint, test_support::Local},
	meta_brainz::test_support::permissive,
	music_brainz::client,
};

const RECORDING: &[u8] = br#"{"id":"3c6e1d4d-7d2c-4b66-a7ef-8d8a5fa3d9b1","title":"a title"}"#;
const ID: &str = "3c6e1d4d-7d2c-4b66-a7ef-8d8a5fa3d9b1";

fn fetch(client: &MusicBrainzClient) -> Option<Recording> {
	block_on(Recording::fetch().id(ID).execute_with_client_async(client)).ok()
}

#[test]
fn the_client_reads_a_recording_from_the_endpoint_it_was_pointed_at() {
	let local = Local::in_turn(vec![Answer::new(200, RECORDING)]);
	let agent = agent_on(Arc::new(Manual::at(SystemTime::UNIX_EPOCH)));

	let recording =
		fetch(&client(&local.endpoint, &agent, &local.limiter)).expect("the recording is read");

	assert_eq!(recording.title, "a title");
	assert_eq!(local.server.path_list().len(), 1);
	assert!(local.server.path_list()[0].starts_with(&format!("/ws/2/recording/{ID}")));
	assert_eq!(local.server.received("user-agent"), [USER_AGENT]);
}

#[test]
fn the_client_reports_an_endpoint_that_cannot_be_reached() {
	let agent = agent_on(Arc::new(Manual::at(SystemTime::UNIX_EPOCH)));

	assert_eq!(
		fetch(&client(
			&Endpoint::pointed_at("http://127.0.0.1:1"),
			&agent,
			&permissive()
		)),
		None
	);
}
