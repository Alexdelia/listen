use std::{sync::Arc, time::SystemTime};

use async_std::task::block_on;
use listen_agent::{agent_on, test_support::Answer};
use listen_clock::test_support::Manual;
use serde_json::json;

use crate::{
	args::RecommendSort,
	declaration::Source,
	endpoint::test_support::Local,
	recommend::{
		feed::Fed,
		listen_count::{
			feed,
			test_support::{ARTIST, artist, browse},
		},
		skip::Skip,
	},
};

const FIRST: &str = "5ecaf4e8-c19d-4756-b697-20b8478b0c8c";
const SECOND: &str = "aaaaaaaa-c19d-4756-b697-20b8478b0c8c";

fn popularity(listen_first: u64, listen_second: u64) -> Answer {
	Answer::new(
		200,
		json!([
			{"recording_mbid": FIRST, "total_listen_count": listen_first, "total_user_count": 3_u64},
			{"recording_mbid": SECOND, "total_listen_count": listen_second, "total_user_count": 4_u64},
		])
		.to_string()
		.as_bytes(),
	)
}

fn catalogue() -> Vec<Answer> {
	vec![
		artist(ARTIST, "Pendulum"),
		browse(
			2,
			&[(FIRST, Some("2008-05-09")), (SECOND, Some("2010-05-24"))],
		),
	]
}

fn mbid() -> Source {
	ARTIST.parse().expect("a uuid")
}

fn fed(local: &Local, sort: RecommendSort) -> miette::Result<Fed> {
	let agent = agent_on(Arc::new(Manual::at(SystemTime::UNIX_EPOCH)));

	block_on(feed(mbid(), sort, &local.remote(), &agent))
}

fn mbid_order(fed: &mut Fed) -> Vec<String> {
	let mut seen = Vec::new();

	while let Some(recommendation) = fed.feed.next(&Skip::default()).expect("a queue") {
		seen.push(recommendation.mbid.to_string());
	}

	seen
}

#[test]
fn the_most_listened_recording_comes_first_by_popularity() {
	let mut answer = catalogue();
	answer.push(popularity(100, 900));
	let local = Local::in_turn(answer);

	let mut fed = fed(&local, RecommendSort::Popularity).expect("a feed");

	assert_eq!(mbid_order(&mut fed), [SECOND, FIRST]);
}

#[test]
fn the_newest_recording_comes_first_by_release() {
	let mut answer = catalogue();
	answer.push(popularity(900, 100));
	let local = Local::in_turn(answer);

	let mut fed = fed(&local, RecommendSort::Newest).expect("a feed");

	assert_eq!(mbid_order(&mut fed), [SECOND, FIRST]);
}

#[test]
fn the_report_counts_the_catalogue_the_dates_and_the_ranked() {
	let mut answer = catalogue();
	answer.push(popularity(100, 0));
	let local = Local::in_turn(answer);

	let fed = fed(&local, RecommendSort::Popularity).expect("a feed");

	assert_eq!(
		serde_json::to_value(&fed.report).unwrap(),
		json!({"listen_count": {
			"artist": "Pendulum",
			"dated": 2_i32,
			"ranked": 1_i32,
			"recording": 2_i32,
			"sort": "popularity"
		}})
	);
}

#[test]
fn the_catalogue_comes_from_musicbrainz_and_the_counts_from_listenbrainz() {
	let mut answer = catalogue();
	answer.push(popularity(100, 900));
	let local = Local::in_turn(answer);

	let fed = fed(&local, RecommendSort::Popularity).expect("a feed");
	drop(fed);

	let path = local.server.path_list();
	assert_eq!(path.len(), 3);
	assert!(path[0].starts_with(&format!("/ws/2/artist/{ARTIST}")));
	assert!(path[1].starts_with("/ws/2/recording?"));
	assert_eq!(path[2], "/1/popularity/recording");
	assert_eq!(
		serde_json::from_str::<serde_json::Value>(&local.server.body_list()[2])
			.expect("the body is json"),
		json!({"recording_mbids": [FIRST, SECOND]})
	);
}

#[test]
fn an_artist_without_recording_asks_listenbrainz_nothing() {
	let local = Local::in_turn(vec![artist(ARTIST, "Pendulum"), browse(0, &[])]);

	let mut fed = fed(&local, RecommendSort::Popularity).expect("a feed");

	assert_eq!(mbid_order(&mut fed), Vec::<String>::new());
	assert_eq!(local.server.path_list().len(), 2);
}

#[test]
fn a_mbid_that_is_no_artist_has_no_feed() {
	let local = Local::in_turn(vec![
		Answer::new(404, b"{\"error\":\"Not Found\"}"),
		Answer::new(404, b"{\"error\":\"Not Found\"}"),
	]);

	let error = fed(&local, RecommendSort::Popularity)
		.err()
		.expect("no artist");

	assert_eq!(error.to_string(), format!("no artist under {ARTIST}"));
}

#[test]
fn a_popularity_listenbrainz_refuses_fails_the_feed() {
	let mut answer = catalogue();
	answer.push(Answer::new(500, b"broken"));
	let local = Local::in_turn(answer);

	let error = fed(&local, RecommendSort::Popularity).err().expect("a 500");

	assert!(
		error
			.to_string()
			.starts_with("failed to fetch the popularity of 2 recording"),
		"{error}"
	);
}

#[test]
fn a_popularity_that_is_not_json_fails_the_feed() {
	let mut answer = catalogue();
	answer.push(Answer::new(200, b"not json"));
	let local = Local::in_turn(answer);

	let error = fed(&local, RecommendSort::Popularity)
		.err()
		.expect("a broken body");

	assert_eq!(error.to_string(), "failed to parse recording popularity");
}
