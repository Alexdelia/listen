use listen_agent::test_support::Answer;

use crate::{
	args::{RecommendSort, RecommendSource},
	meta_brainz::test_support::permissive,
	recommend::{
		assemble::remote::{listen_count, username},
		feed::Report,
		skip::Skip,
		test_support::{
			ARTIST, FIRST, SECOND, catalogue, collaborative_filtering, popularity, served,
		},
	},
};

const MISSING_PLAYLIST: &str = "failed to fetch the playlists created for alexdelia";

fn not_found() -> Answer {
	Answer::new(404, b"{}")
}

#[test]
fn a_collaborative_filtering_source_feeds_the_recommendations_the_server_computed() {
	let (mut world, _heard, server) = served(vec![collaborative_filtering(&[FIRST])]);

	let mut fed = username(
		&mut world,
		"alexdelia",
		RecommendSource::CollaborativeFiltering,
		&permissive(),
	)
	.unwrap();

	assert_eq!(fed.len(), 1);
	assert!(matches!(
		&fed[0].report,
		Report::CollaborativeFiltering { username } if username == "alexdelia"
	));
	assert_eq!(server.path_list(), Vec::<String>::new());
	let first = fed[0].feed.next(&Skip::default()).unwrap().unwrap();
	assert_eq!(first.mbid.to_string(), FIRST);
	assert_eq!(
		server.path_list(),
		["/1/cf/recommendation/user/alexdelia/recording?count=50&offset=0"]
	);
}

#[test]
fn a_missing_weekly_playlist_is_told_on_err_when_the_source_tolerates_it() {
	let (mut world, heard, _server) = served(vec![not_found()]);

	let fed = username(
		&mut world,
		"alexdelia",
		RecommendSource::WeeklyExploration,
		&permissive(),
	)
	.unwrap();

	assert!(fed.is_empty());
	assert!(
		heard.err.text().contains(MISSING_PLAYLIST),
		"{}",
		heard.err.text()
	);
}

#[test]
fn every_source_of_a_username_is_fed_when_all_is_asked_and_a_playlist_is_missing() {
	let (mut world, heard, _server) = served(vec![not_found()]);

	let fed = username(&mut world, "alexdelia", RecommendSource::All, &permissive()).unwrap();

	assert_eq!(fed.len(), 1);
	assert!(matches!(
		&fed[0].report,
		Report::CollaborativeFiltering {
			username: _username
		}
	));
	assert!(heard.err.text().contains(MISSING_PLAYLIST));
}

#[test]
fn a_missing_weekly_playlist_of_an_explicit_week_stops_the_run() {
	let (mut world, _heard, _server) = served(vec![not_found()]);

	let error = username(
		&mut world,
		"alexdelia",
		RecommendSource::WeeklyExplorationLastWeek,
		&permissive(),
	)
	.err()
	.unwrap();

	assert!(error.to_string().starts_with(MISSING_PLAYLIST), "{error}");
}

#[test]
fn an_artist_feeds_its_recordings_by_how_many_listened_to_them() {
	let mut answer = catalogue();
	answer.push(popularity());
	let (world, _heard, _server) = served(answer);

	let mut fed = listen_count(
		&world,
		ARTIST.parse().unwrap(),
		RecommendSort::Popularity,
		&permissive(),
	)
	.unwrap();

	assert!(matches!(fed.report, Report::ListenCount(_)));
	let first = fed.feed.next(&Skip::default()).unwrap().unwrap();
	assert_eq!(first.mbid.to_string(), SECOND);
}

#[test]
fn an_artist_the_server_does_not_know_stops_the_run() {
	let (world, _heard, _server) = served(vec![not_found()]);

	let result = listen_count(
		&world,
		ARTIST.parse().unwrap(),
		RecommendSort::Popularity,
		&permissive(),
	);

	assert_eq!(
		result.err().unwrap().to_string(),
		format!("no artist under {ARTIST}")
	);
}
