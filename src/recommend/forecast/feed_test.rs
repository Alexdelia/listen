use std::fs;

use crate::{
	declaration::Quality,
	recommend::{
		feed::{Fed, Report as FedReport},
		forecast::{
			feed::feed,
			test_support::{LOVED, Scratch, arg, clock, db, fans, local, mbid},
		},
		log::Log,
		skip::Skip,
	},
};

const LIKED_SEED: u32 = 0;
const AVOIDED_SEED: u32 = 1;
const NEAR_LIKED: u32 = 2;
const NEAR_AVOIDED: u32 = 3;

const DECLARED: [(u32, Quality); 2] = [(LIKED_SEED, 3), (AVOIDED_SEED, 0)];

fn listen() -> Vec<(u32, u32, u16)> {
	[
		fans(0..5, LIKED_SEED, LOVED),
		fans(0..5, NEAR_LIKED, LOVED),
		fans(5..10, AVOIDED_SEED, LOVED),
		fans(5..10, NEAR_AVOIDED, LOVED),
	]
	.concat()
}

fn passing(report: FedReport) -> usize {
	let FedReport::Forecast(forecast) = report else {
		panic!("not a forecast report");
	};

	serde_json::to_value(forecast).unwrap()["passing"]
		.as_u64()
		.and_then(|passing| usize::try_from(passing).ok())
		.unwrap()
}

#[test]
fn a_candidate_expected_above_neutral_is_fed_and_counted_as_passing() {
	let scratch = Scratch::new("feed_passing");
	let island = scratch.path().join("island.jsonl");
	let local = local(db(&listen(), &DECLARED, &[]), &DECLARED);

	let Fed { mut feed, report } = feed(
		&local,
		&arg(false),
		Log::off(),
		&island,
		scratch.path(),
		clock(),
	)
	.unwrap();

	assert_eq!(passing(report), 1);
	let first = feed.next(&Skip::default()).unwrap().unwrap();
	assert_eq!(first.mbid, mbid(NEAR_LIKED));
	assert!(feed.next(&Skip::default()).unwrap().is_none());
}

#[test]
fn nothing_expected_above_neutral_feeds_nothing() {
	let scratch = Scratch::new("feed_failing");
	let island = scratch.path().join("island.jsonl");
	let declared = [(AVOIDED_SEED, 0)];
	let local = local(db(&listen(), &declared, &[]), &declared);

	let Fed { mut feed, report } = feed(
		&local,
		&arg(false),
		Log::off(),
		&island,
		scratch.path(),
		clock(),
	)
	.unwrap();

	assert_eq!(passing(report), 0);
	assert!(feed.next(&Skip::default()).unwrap().is_none());
}

#[test]
fn a_known_artist_is_fed_only_when_asked_to() {
	let scratch = Scratch::new("feed_known_artist");
	let island = scratch.path().join("island.jsonl");
	let shared = [(NEAR_LIKED, LIKED_SEED)];
	let local = local(db(&listen(), &DECLARED, &shared), &DECLARED);

	let blocked = feed(
		&local,
		&arg(false),
		Log::off(),
		&island,
		scratch.path(),
		clock(),
	)
	.unwrap();
	let allowed = feed(
		&local,
		&arg(true),
		Log::off(),
		&island,
		scratch.path(),
		clock(),
	)
	.unwrap();

	assert_eq!(passing(blocked.report), 0);
	assert_eq!(passing(allowed.report), 1);
}

#[test]
fn the_fed_picks_are_logged_where_the_feed_was_told() {
	let scratch = Scratch::new("feed_logged");
	let island = scratch.path().join("island.jsonl");
	let local = local(db(&listen(), &DECLARED, &[]), &DECLARED);
	let log = scratch.path().join("forecast.jsonl");

	let mut fed = feed(
		&local,
		&arg(false),
		Log::file(log.clone()),
		&island,
		scratch.path(),
		clock(),
	)
	.unwrap();
	drop(fed.feed.next(&Skip::default()).unwrap());

	assert_eq!(fs::read_to_string(log).unwrap().lines().count(), 1);
}

#[test]
fn an_index_without_its_tables_feeds_nothing() {
	let scratch = Scratch::new("feed_bare");
	let island = scratch.path().join("island.jsonl");
	let local = local(duckdb::Connection::open_in_memory().unwrap(), &DECLARED);

	assert!(
		feed(
			&local,
			&arg(false),
			Log::off(),
			&island,
			scratch.path(),
			clock(),
		)
		.is_err()
	);
}

#[test]
fn a_forecast_log_that_cannot_be_read_feeds_nothing() {
	let scratch = Scratch::new("feed_unreadable");
	let island = scratch.path().join("island.jsonl");
	fs::create_dir_all(scratch.path().join("forecast.jsonl")).unwrap();
	let local = local(db(&listen(), &DECLARED, &[]), &DECLARED);

	assert!(
		feed(
			&local,
			&arg(false),
			Log::off(),
			&island,
			scratch.path(),
			clock(),
		)
		.is_err()
	);
}

#[test]
fn an_index_that_cannot_list_candidates_feeds_nothing() {
	let scratch = Scratch::new("feed_no_artist");
	let island = scratch.path().join("island.jsonl");
	let db = db(&listen(), &DECLARED, &[]);
	db.execute_batch("drop table recording_artist").unwrap();
	let local = local(db, &DECLARED);

	assert!(
		feed(
			&local,
			&arg(true),
			Log::off(),
			&island,
			scratch.path(),
			clock(),
		)
		.is_err()
	);
}
