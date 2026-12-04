use std::fs;

use crate::{
	args::{IslandArg, RecommendSource},
	meta_brainz::test_support::permissive,
	recommend::{
		assemble::built::built,
		feed::Report,
		mode::Mode,
		test_support::{
			ARTIST, Ground, catalogue, collaborative_filtering, plain_arg, popularity, request,
			served,
		},
	},
};

const TRACE: Mode = Mode::Trace { limit: 5 };

#[test]
fn the_island_source_is_built_from_the_index_alone() {
	let ground = Ground::new("built_island");
	ground.standing_index();
	let (mut world, _heard, server) = served(Vec::new());
	let arg = plain_arg();

	let built = built(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Island, None),
		TRACE,
		&permissive(),
	)
	.unwrap()
	.unwrap();

	assert!(matches!(built.fed[0].report, Report::Island(_)));
	assert!(built.local.is_some());
	assert_eq!(server.path_list(), Vec::<String>::new());
}

#[test]
fn the_forecast_source_is_built_from_the_index_alone() {
	let ground = Ground::new("built_forecast");
	ground.standing_index();
	let (mut world, _heard, _server) = served(Vec::new());
	let arg = plain_arg();

	let built = built(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Forecast, None),
		TRACE,
		&permissive(),
	)
	.unwrap()
	.unwrap();

	assert!(matches!(built.fed[0].report, Report::Forecast(_)));
}

#[test]
fn a_backtest_builds_nothing_to_walk() {
	let ground = Ground::new("built_backtest");
	ground.standing_index();
	let (mut world, heard, _server) = served(Vec::new());
	let arg = IslandArg {
		backtest: true,
		..plain_arg()
	};

	let built = built(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::Forecast, None),
		TRACE,
		&permissive(),
	)
	.unwrap();

	assert!(built.is_none());
	assert!(heard.out.text().contains("rated picks"));
}

#[test]
fn an_artist_target_is_built_from_what_listeners_played() {
	let ground = Ground::new("built_artist");
	let mut answer = catalogue();
	answer.push(popularity());
	let (mut world, _heard, _server) = served(answer);
	let arg = plain_arg();

	let built = built(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::ListenBrainz, Some(ARTIST)),
		TRACE,
		&permissive(),
	)
	.unwrap()
	.unwrap();

	assert!(matches!(built.fed[0].report, Report::ListenCount(_)));
	assert!(built.local.is_none());
}

#[test]
fn a_username_target_is_built_from_what_the_server_recommends() {
	let ground = Ground::new("built_username");
	let (mut world, _heard, _server) = served(vec![collaborative_filtering(&[])]);
	let arg = plain_arg();

	let built = built(
		&mut world,
		&ground.place(),
		request(
			&arg,
			RecommendSource::CollaborativeFiltering,
			Some("alexdelia"),
		),
		TRACE,
		&permissive(),
	)
	.unwrap()
	.unwrap();

	assert!(matches!(
		&built.fed[0].report,
		Report::CollaborativeFiltering { username } if username == "alexdelia"
	));
}

#[test]
fn a_walk_without_a_target_takes_the_username_remembered() {
	let ground = Ground::new("built_remembered");
	fs::write(ground.cache().join("username"), "alexdelia").unwrap();
	let (mut world, _heard, _server) = served(vec![collaborative_filtering(&[])]);
	let arg = plain_arg();

	let built = built(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::CollaborativeFiltering, None),
		Mode::Interactive,
		&permissive(),
	)
	.unwrap()
	.unwrap();

	assert!(matches!(
		&built.fed[0].report,
		Report::CollaborativeFiltering { username } if username == "alexdelia"
	));
}

#[test]
fn a_trace_without_a_target_and_nothing_remembered_says_how_to_name_one() {
	let ground = Ground::new("built_unnamed");
	let (mut world, _heard, _server) = served(Vec::new());
	let arg = plain_arg();

	let error = built(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::CollaborativeFiltering, None),
		TRACE,
		&permissive(),
	)
	.err()
	.unwrap();

	assert_eq!(error.to_string(), "no listenbrainz username remembered");
}
