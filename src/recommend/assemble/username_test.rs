use std::fs;

use console::strip_ansi_codes;
use listen_agent::test_support::Answer;

use crate::{
	args::{RecommendSort, RecommendSource},
	meta_brainz::test_support::permissive,
	recommend::{
		assemble::username::username,
		feed::Report,
		island,
		mode::Mode,
		test_support::{Ground, collaborative_filtering, plain_arg, request, served},
	},
	world::test_support::RefusingOn,
};

const TRACE: Mode = Mode::Trace { limit: 5 };
const NAME: &str = "alexdelia";

fn not_found() -> Answer {
	Answer::new(404, b"{}")
}

#[test]
fn a_collaborative_filtering_source_feeds_the_username_and_opens_no_index() {
	let ground = Ground::new("username_cf");
	let (mut world, heard, _server) = served(vec![collaborative_filtering(&[])]);
	let arg = plain_arg();

	let built = username(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::CollaborativeFiltering, Some(NAME)),
		TRACE,
		NAME,
		&permissive(),
	)
	.unwrap();

	assert_eq!(built.fed.len(), 1);
	assert!(built.local.is_none());
	assert_eq!(heard.err.text(), "");
}

#[test]
fn all_without_an_index_says_so_and_feeds_only_the_remote_sources() {
	let ground = Ground::new("username_all_unindexed");
	let (mut world, heard, _server) = served(vec![not_found()]);
	let arg = plain_arg();

	let built = username(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::All, Some(NAME)),
		TRACE,
		NAME,
		&permissive(),
	)
	.unwrap();

	assert_eq!(built.fed.len(), 1);
	assert!(built.local.is_none());
	assert!(
		strip_ansi_codes(&heard.err.text())
			.ends_with("no island index, run --source island to build it\n"),
		"{}",
		heard.err.text()
	);
}

#[test]
fn all_with_an_index_feeds_the_remote_sources_then_the_island_then_the_forecast() {
	let ground = Ground::new("username_all_indexed");
	ground.standing_index();
	let (mut world, _heard, _server) = served(vec![not_found()]);
	let arg = plain_arg();

	let built = username(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::All, Some(NAME)),
		TRACE,
		NAME,
		&permissive(),
	)
	.unwrap();

	assert!(matches!(
		&built.fed[0].report,
		Report::CollaborativeFiltering {
			username: _username
		}
	));
	assert!(matches!(built.fed[1].report, Report::Island(_)));
	assert!(matches!(built.fed[2].report, Report::Forecast(_)));
	assert_eq!(built.fed.len(), 3);
	assert_eq!(built.local.unwrap().index.meta.built, "2026-08-15");
}

#[test]
fn a_sort_that_needs_an_artist_is_refused_before_the_server_is_asked() {
	let ground = Ground::new("username_newest");
	let (mut world, _heard, server) = served(Vec::new());
	let arg = plain_arg();
	let mut asked = request(&arg, RecommendSource::CollaborativeFiltering, Some(NAME));
	asked.sort = RecommendSort::Newest;

	let error = username(
		&mut world,
		&ground.place(),
		asked,
		TRACE,
		NAME,
		&permissive(),
	)
	.err()
	.unwrap();

	assert_eq!(
		error.to_string(),
		"sort newest needs an artist mbid, not a username"
	);
	assert_eq!(server.path_list(), Vec::<String>::new());
}

#[test]
fn a_remote_source_that_fails_stops_the_run_before_the_index_is_looked_at() {
	let ground = Ground::new("username_remote_fails");
	let (mut world, _heard, _server) = served(vec![not_found()]);
	let arg = plain_arg();

	let error = username(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::WeeklyExplorationLastWeek, Some(NAME)),
		TRACE,
		NAME,
		&permissive(),
	)
	.err()
	.unwrap();

	assert!(
		error
			.to_string()
			.starts_with("failed to fetch the playlists created for alexdelia"),
		"{error}"
	);
}

#[test]
fn an_err_that_refuses_the_missing_index_notice_stops_the_run() {
	let ground = Ground::new("username_notice_refused");
	let (mut world, _heard, _server) = served(vec![not_found()]);
	world.err = Box::new(RefusingOn("no island index"));
	let arg = plain_arg();

	let error = username(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::All, Some(NAME)),
		TRACE,
		NAME,
		&permissive(),
	)
	.err()
	.unwrap();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn an_index_that_cannot_be_opened_stops_the_run() {
	let ground = Ground::new("username_index_unopened");
	ground.standing_index();
	fs::remove_file(ground.declaration()).unwrap();
	let (mut world, _heard, _server) = served(vec![not_found()]);
	let arg = plain_arg();

	let error = username(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::All, Some(NAME)),
		TRACE,
		NAME,
		&permissive(),
	)
	.err()
	.unwrap();

	assert!(error.to_string().starts_with("cannot read "), "{error}");
}

#[test]
fn an_index_the_feeds_cannot_be_read_from_stops_the_run() {
	let ground = Ground::new("username_index_bare");
	ground.bare_index();
	let (mut world, _heard, _server) = served(vec![not_found()]);
	let arg = plain_arg();

	let result = username(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::All, Some(NAME)),
		TRACE,
		NAME,
		&permissive(),
	);

	assert!(result.is_err());
}

#[test]
fn an_island_log_the_forecast_cannot_read_stops_the_run() {
	let ground = Ground::new("username_forecast_log_unread");
	ground.standing_index();
	fs::create_dir_all(island::log_path(ground.cache())).unwrap();
	let (mut world, _heard, _server) = served(vec![not_found()]);
	let arg = plain_arg();

	let result = username(
		&mut world,
		&ground.place(),
		request(&arg, RecommendSource::All, Some(NAME)),
		TRACE,
		NAME,
		&permissive(),
	);

	let error = result.err().unwrap();

	assert!(error.to_string().starts_with("cannot read "), "{error}");
}
