use std::fs;

use serde_json::Value;

use crate::{
	args::{IslandArg, RecommendSource},
	meta_brainz::test_support::permissive,
	recommend::{
		session::session,
		test_support::{
			FIRST, Ground, SECOND, collaborative_filtering, plain_arg, request, served,
		},
	},
	world::test_support::Refusing,
};

const NAME: &str = "alexdelia";

fn json(text: &str) -> Value {
	serde_json::from_str(text).unwrap()
}

#[test]
fn a_trace_lists_what_the_server_recommends_as_json_on_out() {
	let ground = Ground::new("session_trace");
	let (mut world, heard, _server) = served(vec![collaborative_filtering(&[FIRST, SECOND])]);
	let arg = plain_arg();
	let mut asked = request(&arg, RecommendSource::CollaborativeFiltering, Some(NAME));
	asked.trace = Some(10);

	session(&mut world, &ground.place(), &permissive(), asked, false).unwrap();

	let value = json(&heard.out.text());
	assert_eq!(value["recommendation"][0]["mbid"], FIRST);
	assert_eq!(value["recommendation"][1]["mbid"], SECOND);
	assert_eq!(
		value["feed"][0]["collaborative_filtering"]["username"],
		NAME
	);
	assert!(value.get("index").is_none());
	assert_eq!(heard.err.text(), "");
}

#[test]
fn a_trace_leaves_out_what_is_declared_and_says_why() {
	let ground = Ground::new("session_declared");
	ground.declare(&format!("[(s: \"{FIRST}\", q: 2, playlist: [])]"));
	let (mut world, heard, _server) = served(vec![collaborative_filtering(&[FIRST, SECOND])]);
	let arg = plain_arg();
	let mut asked = request(&arg, RecommendSource::CollaborativeFiltering, Some(NAME));
	asked.trace = Some(10);

	session(&mut world, &ground.place(), &permissive(), asked, false).unwrap();

	let value = json(&heard.out.text());
	assert_eq!(value["recommendation"].as_array().unwrap().len(), 1);
	assert_eq!(value["recommendation"][0]["mbid"], SECOND);
	assert_eq!(value["skipped"][0]["mbid"], FIRST);
	assert_eq!(value["skipped"][0]["reason"], "declared");
	assert_eq!(value["skip"]["declared"], 1_u64);
}

#[test]
fn a_trace_over_the_island_source_states_the_index_it_read() {
	let ground = Ground::new("session_island");
	ground.standing_index();
	let (mut world, heard, _server) = served(Vec::new());
	let arg = plain_arg();
	let mut asked = request(&arg, RecommendSource::Island, None);
	asked.trace = Some(10);

	session(&mut world, &ground.place(), &permissive(), asked, false).unwrap();

	let value = json(&heard.out.text());
	assert_eq!(value["index"]["built"], "2026-08-15");
	assert!(value["feed"][0]["island"].is_object());
	assert_eq!(value["recommendation"], Value::Array(Vec::new()));
}

#[test]
fn a_backtest_prints_its_summary_and_walks_nothing() {
	let ground = Ground::new("session_backtest");
	ground.standing_index();
	let (mut world, heard, _server) = served(Vec::new());
	let arg = IslandArg {
		backtest: true,
		..plain_arg()
	};
	let mut asked = request(&arg, RecommendSource::Forecast, None);
	asked.trace = Some(10);

	session(&mut world, &ground.place(), &permissive(), asked, false).unwrap();

	assert!(heard.out.text().contains("rated picks"));
	assert!(!heard.out.text().contains("recommendation"));
}

#[test]
fn a_walk_with_nothing_to_show_ends_without_a_word() {
	let ground = Ground::new("session_walk_empty");
	let (mut world, heard, _server) = served(vec![collaborative_filtering(&[])]);
	let arg = plain_arg();

	session(
		&mut world,
		&ground.place(),
		&permissive(),
		request(&arg, RecommendSource::CollaborativeFiltering, Some(NAME)),
		false,
	)
	.unwrap();

	assert_eq!(heard.out.text(), "");
	assert_eq!(heard.err.text(), "");
}

#[test]
fn a_walk_stops_when_the_first_recommendation_cannot_be_shown() {
	let ground = Ground::new("session_walk_refused");
	let (mut world, _heard, _server) = served(vec![collaborative_filtering(&[FIRST])]);
	world.out = Box::new(Refusing);
	let arg = plain_arg();

	let error = session(
		&mut world,
		&ground.place(),
		&permissive(),
		request(&arg, RecommendSource::CollaborativeFiltering, Some(NAME)),
		false,
	)
	.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn a_declaration_that_cannot_be_read_stops_the_run_before_anything_is_shown() {
	let ground = Ground::new("session_undeclared");
	fs::remove_file(ground.declaration()).unwrap();
	let (mut world, heard, _server) = served(vec![collaborative_filtering(&[FIRST])]);
	let arg = plain_arg();
	let mut asked = request(&arg, RecommendSource::CollaborativeFiltering, Some(NAME));
	asked.trace = Some(10);

	let error = session(&mut world, &ground.place(), &permissive(), asked, false).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", ground.declaration().display())
	);
	assert_eq!(heard.out.text(), "");
}

#[test]
fn a_source_the_target_cannot_have_stops_the_run_before_the_server_is_asked() {
	let ground = Ground::new("session_unfit");
	let (mut world, _heard, server) = served(Vec::new());
	let arg = plain_arg();

	let error = session(
		&mut world,
		&ground.place(),
		&permissive(),
		request(&arg, RecommendSource::ListenBrainz, Some(NAME)),
		false,
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		"source listenbrainz needs an artist mbid, not a username"
	);
	assert_eq!(server.path_list(), Vec::<String>::new());
}
