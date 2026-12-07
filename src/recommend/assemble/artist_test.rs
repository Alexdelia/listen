use listen_agent::test_support::Answer;

use crate::{
	args::RecommendSource,
	meta_brainz::test_support::permissive,
	recommend::{
		assemble::artist::artist,
		feed::Report,
		test_support::{ARTIST, catalogue, plain_arg, popularity, request, served},
	},
};

#[test]
fn an_artist_is_walked_through_the_recordings_listeners_played() {
	let mut answer = catalogue();
	answer.push(popularity());
	let (world, _heard, _server) = served(answer);
	let arg = plain_arg();

	let built = artist(
		&world,
		request(&arg, RecommendSource::ListenBrainz, Some(ARTIST)),
		ARTIST.parse().unwrap(),
		&permissive(),
	)
	.unwrap();

	assert_eq!(built.fed.len(), 1);
	assert!(matches!(built.fed[0].report, Report::ListenCount(_)));
	assert!(built.local.is_none());
}

#[test]
fn a_source_that_walks_usernames_is_refused_an_artist_before_the_server_is_asked() {
	let (world, _heard, server) = served(Vec::new());
	let arg = plain_arg();

	let error = artist(
		&world,
		request(&arg, RecommendSource::CollaborativeFiltering, Some(ARTIST)),
		ARTIST.parse().unwrap(),
		&permissive(),
	)
	.err()
	.unwrap();

	assert_eq!(
		error.to_string(),
		"source collaborative-filtering needs a username, not an mbid"
	);
	assert_eq!(server.path_list(), Vec::<String>::new());
}

#[test]
fn an_artist_the_server_does_not_know_stops_the_run() {
	let (world, _heard, _server) = served(vec![Answer::new(404, b"{}")]);
	let arg = plain_arg();

	let result = artist(
		&world,
		request(&arg, RecommendSource::ListenBrainz, Some(ARTIST)),
		ARTIST.parse().unwrap(),
		&permissive(),
	);

	assert_eq!(
		result.err().unwrap().to_string(),
		format!("no artist under {ARTIST}")
	);
}
