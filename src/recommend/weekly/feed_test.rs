use console::strip_ansi_codes;
use listen_agent::test_support::Answer;

use crate::{
	args::RecommendSource,
	endpoint::test_support::Local,
	recommend::{
		feed::Fed,
		skip::Skip,
		weekly::{
			feed,
			test_support::{BARE_EXTENSION, CREATED_FOR, PLAYLIST},
		},
	},
	world::test_support::Refusing,
};

const LAST_WEEK: &str = "/1/playlist/33333333-3333-3333-3333-333333333333";
const CURRENT_WEEK: &str = "/1/playlist/66666666-6666-6666-6666-666666666666";
const CREATED_FOR_PATH: &str = "/1/user/rob/playlists/createdfor?count=1000";
const NO_PLAYLIST: &[u8] = br#"{"playlists":[]}"#;

fn weekly(local: &Local, source: RecommendSource) -> (miette::Result<Option<Fed>>, String) {
	let mut err = Vec::new();
	let fed = feed("rob", source, &local.remote(), &mut err);

	(fed, String::from_utf8(err).expect("utf8"))
}

fn fed(local: &Local, source: RecommendSource) -> Fed {
	weekly(local, source)
		.0
		.expect("a feed")
		.expect("a weekly feed")
}

fn mbid_order(fed: &mut Fed) -> Vec<String> {
	let mut seen = Vec::new();

	while let Some(recommendation) = fed.feed.next(&Skip::default()).expect("a queue") {
		seen.push(recommendation.mbid.to_string());
	}

	seen
}

#[test]
fn a_source_without_weekly_exploration_reads_nothing() {
	let local = Local::in_turn(Vec::new());

	let (fed, err) = weekly(&local, RecommendSource::CollaborativeFiltering);

	assert!(fed.expect("no error").is_none());
	assert_eq!(err, "");
	assert_eq!(local.server.path_list(), Vec::<String>::new());
}

#[test]
fn every_chosen_playlist_is_read_last_week_before_current_week() {
	let local = Local::in_turn(vec![
		Answer::new(200, CREATED_FOR.as_bytes()),
		Answer::new(200, PLAYLIST.as_bytes()),
		Answer::new(200, PLAYLIST.as_bytes()),
	]);

	let mut fed = fed(&local, RecommendSource::All);

	assert_eq!(
		local.server.path_list(),
		[CREATED_FOR_PATH, LAST_WEEK, CURRENT_WEEK]
	);
	assert_eq!(
		mbid_order(&mut fed),
		[
			"5ecaf4e8-c19d-4756-b697-20b8478b0c8c",
			"aaaaaaaa-c19d-4756-b697-20b8478b0c8c",
			"5ecaf4e8-c19d-4756-b697-20b8478b0c8c",
			"aaaaaaaa-c19d-4756-b697-20b8478b0c8c"
		]
	);
}

#[test]
fn the_report_names_the_user_and_the_weeks_read() {
	let local = Local::in_turn(vec![
		Answer::new(200, CREATED_FOR.as_bytes()),
		Answer::new(200, PLAYLIST.as_bytes()),
		Answer::new(200, PLAYLIST.as_bytes()),
	]);

	let fed = fed(&local, RecommendSource::All);

	assert_eq!(
		serde_json::to_value(&fed.report).unwrap(),
		serde_json::json!({"weekly_exploration": {
			"username": "rob",
			"week": ["2026-07-12", "2026-07-28"]
		}})
	);
}

#[test]
fn a_week_asked_for_alone_reads_that_week_only() {
	let local = Local::in_turn(vec![
		Answer::new(200, CREATED_FOR.as_bytes()),
		Answer::new(200, PLAYLIST.as_bytes()),
	]);

	let fed = fed(&local, RecommendSource::WeeklyExplorationCurrentWeek);
	drop(fed);

	assert_eq!(local.server.path_list(), [CREATED_FOR_PATH, CURRENT_WEEK]);
}

#[test]
fn playlists_that_cannot_be_listed_are_told_and_skipped_when_missing_is_tolerated() {
	let local = Local::in_turn(vec![Answer::new(404, b"no such user")]);

	let (fed, err) = weekly(&local, RecommendSource::All);

	assert!(fed.expect("tolerated").is_none());
	assert!(
		err.contains("failed to fetch the playlists created for rob"),
		"{err}"
	);
	assert!(err.ends_with('\n'), "{err}");
}

#[test]
fn playlists_that_cannot_be_listed_fail_a_week_asked_for() {
	let local = Local::in_turn(vec![Answer::new(404, b"no such user")]);

	let (fed, err) = weekly(&local, RecommendSource::WeeklyExplorationLastWeek);

	assert!(fed.is_err());
	assert_eq!(err, "");
}

#[test]
fn a_playlist_list_that_is_not_json_is_told_as_a_parse_failure() {
	let local = Local::in_turn(vec![Answer::new(200, b"not json")]);

	let (fed, err) = weekly(&local, RecommendSource::WeeklyExploration);

	assert!(fed.expect("tolerated").is_none());
	assert!(
		err.contains("failed to parse created for playlists"),
		"{err}"
	);
}

#[test]
fn no_weekly_playlist_is_told_when_missing_is_tolerated() {
	let local = Local::in_turn(vec![Answer::new(200, NO_PLAYLIST)]);

	let (fed, err) = weekly(&local, RecommendSource::All);

	assert!(fed.expect("tolerated").is_none());
	assert_eq!(
		strip_ansi_codes(&err),
		"no weekly-exploration playlist for rob\n"
	);
}

#[test]
fn no_weekly_playlist_fails_a_week_asked_for() {
	let local = Local::in_turn(vec![Answer::new(200, BARE_EXTENSION.as_bytes())]);

	let (fed, err) = weekly(&local, RecommendSource::WeeklyExplorationLastWeek);

	let error = fed.err().expect("a missing week is an error");
	assert_eq!(error.to_string(), "no weekly-exploration playlist for rob");
	assert_eq!(
		error.help().map(|help| help.to_string()),
		Some("listenbrainz keeps the two most recent, generated every monday".to_owned())
	);
	assert_eq!(err, "");
}

#[test]
fn a_playlist_that_cannot_be_read_is_told_and_the_other_still_counts() {
	let local = Local::in_turn(vec![
		Answer::new(200, CREATED_FOR.as_bytes()),
		Answer::new(404, b"gone"),
		Answer::new(200, PLAYLIST.as_bytes()),
	]);

	let mut err = Vec::new();
	let mut fed = feed("rob", RecommendSource::All, &local.remote(), &mut err)
		.expect("tolerated")
		.expect("a weekly feed");

	assert_eq!(mbid_order(&mut fed).len(), 2);
	assert!(
		String::from_utf8(err)
			.expect("utf8")
			.contains("failed to fetch playlist 33333333-3333-3333-3333-333333333333"),
	);
}

#[test]
fn a_playlist_that_cannot_be_read_fails_a_week_asked_for() {
	let local = Local::in_turn(vec![
		Answer::new(200, CREATED_FOR.as_bytes()),
		Answer::new(404, b"gone"),
	]);

	let (fed, _err) = weekly(&local, RecommendSource::WeeklyExplorationLastWeek);

	assert!(fed.is_err());
}

#[test]
fn a_writer_that_refuses_fails_the_notice_of_a_failed_list() {
	let local = Local::in_turn(vec![Answer::new(404, b"no such user")]);

	let fed = feed("rob", RecommendSource::All, &local.remote(), &mut Refusing);

	assert!(fed.is_err());
}

#[test]
fn a_writer_that_refuses_fails_the_notice_of_a_missing_playlist() {
	let local = Local::in_turn(vec![Answer::new(200, NO_PLAYLIST)]);

	let fed = feed("rob", RecommendSource::All, &local.remote(), &mut Refusing);

	assert!(fed.is_err());
}
