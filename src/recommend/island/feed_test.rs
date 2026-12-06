use std::{fs, path::Path};

use console::Term;
use listen_prompt::test_support::typing::typing;
use serde_json::Value;

use crate::{
	args::IslandArg,
	recommend::{
		feed::{Fed, Feed},
		island::{
			feed::feed,
			test_support::{
				BRUSHED, LIBRARY, LOVED, SEED, SHOWN_AT, arg, clock, crowded, index, island_origin,
				local, mute, source,
			},
		},
		local::Local,
		log::Log,
		skip::Skip,
	},
	test_support::Scratch,
};

const NOTHING_RECORDED: &str = "/nonexistent/declarative_listen/recording";

const FAN: u32 = 5;
const STRANGER: u32 = 8;

fn listened(recording: &[u32]) -> Local {
	let fan = (0..FAN).flat_map(|user| recording.iter().map(move |one| (user, *one, 100)));
	let stranger = (FAN..STRANGER).map(|user| (user, BRUSHED, 100));
	let listen: Vec<(u32, u32, u32)> = fan.chain(stranger).collect();
	let library: Vec<(u32, u32)> = (0..STRANGER).map(|user| (user, LIBRARY)).collect();

	local(&[(SEED, 4), (BRUSHED, 4)], index(&listen, &library))
}

fn requesting_the_seed() -> IslandArg {
	IslandArg {
		seed: vec![source(SEED)],
		..arg()
	}
}

fn split(fed: Fed) -> (Box<dyn Feed>, Value) {
	(
		fed.feed,
		serde_json::to_value(fed.report).unwrap()["island"].take(),
	)
}

fn fed(local: &Local, island: &IslandArg) -> (Box<dyn Feed>, Value) {
	split(
		feed(
			local,
			island,
			Log::off(),
			clock(),
			mute(),
			Path::new(NOTHING_RECORDED),
		)
		.unwrap(),
	)
}

fn mbid(stream: &mut dyn Feed) -> Option<u8> {
	stream
		.next(&Skip::default())
		.unwrap()
		.map(|picked| picked.mbid.as_bytes()[15])
}

fn island_count(report: &Value) -> usize {
	report["island"].as_array().unwrap().len()
}

#[test]
fn a_library_without_a_seed_listened_to_detects_no_island_and_feeds_nothing() {
	let (mut stream, report) = fed(&crowded(&[]), &arg());

	assert_eq!(report["mode"], "detected");
	assert_eq!(island_count(&report), 0);
	assert_eq!(mbid(stream.as_mut()), None);
}

#[test]
fn every_detected_island_with_a_candidate_is_fed_and_reported() {
	let (mut stream, report) = fed(&crowded(&[true, true]), &arg());

	assert_eq!(report["mode"], "detected");
	assert_eq!(island_count(&report), 2);
	assert_eq!(report["tuning"]["backing"], "head");
	assert_eq!(report["library"]["seed"], 20_u32);
	assert!(mbid(stream.as_mut()).is_some());
	assert!(mbid(stream.as_mut()).is_some());
	assert_eq!(mbid(stream.as_mut()), None);
}

#[test]
fn a_pinned_island_is_the_only_one_fed() {
	let island = IslandArg {
		island: Some("island 1".to_owned()),
		..arg()
	};

	let (mut stream, report) = fed(&crowded(&[true, true]), &island);

	assert_eq!(report["mode"], "pinned");
	assert_eq!(island_count(&report), 1);
	assert!(mbid(stream.as_mut()).is_some());
	assert_eq!(mbid(stream.as_mut()), None);
}

#[test]
fn a_pin_naming_no_island_fails_the_feed() {
	let island = IslandArg {
		island: Some("nowhere".to_owned()),
		..arg()
	};

	assert!(
		feed(
			&crowded(&[true, true]),
			&island,
			Log::off(),
			clock(),
			mute(),
			Path::new(NOTHING_RECORDED)
		)
		.is_err()
	);
}

#[test]
fn a_requested_recording_is_one_island_backed_by_reach() {
	let (mut stream, report) = fed(&listened(&[SEED, LOVED]), &requesting_the_seed());

	assert_eq!(report["mode"], "requested");
	assert_eq!(report["tuning"]["backing"], "reach");
	assert_eq!(island_count(&report), 1);
	assert_eq!(mbid(stream.as_mut()), Some(1));
	assert_eq!(mbid(stream.as_mut()), None);
}

#[test]
fn an_index_that_cannot_score_candidates_fails_the_feed() {
	let local = listened(&[SEED, LOVED]);
	local
		.index
		.db
		.execute_batch("drop table recording_artist;")
		.unwrap();

	assert!(
		feed(
			&local,
			&requesting_the_seed(),
			Log::off(),
			clock(),
			mute(),
			Path::new(NOTHING_RECORDED)
		)
		.is_err()
	);
	assert!(
		feed(
			&local,
			&arg(),
			Log::off(),
			clock(),
			mute(),
			Path::new(NOTHING_RECORDED)
		)
		.is_err()
	);
}

#[test]
fn an_index_without_the_listens_fails_the_feed() {
	let local = listened(&[SEED]);
	local
		.index
		.db
		.execute_batch("drop table user_listen;")
		.unwrap();

	assert!(
		feed(
			&local,
			&arg(),
			Log::off(),
			clock(),
			mute(),
			Path::new(NOTHING_RECORDED)
		)
		.is_err()
	);
}

#[test]
fn every_pick_is_logged_with_the_time_of_the_clock_given() {
	let scratch = Scratch::new("island_feed_logged");
	let log = scratch.path().join("recommended.jsonl");

	let fed = feed(
		&listened(&[SEED, LOVED]),
		&requesting_the_seed(),
		Log::file(log.clone()),
		clock(),
		mute(),
		Path::new(NOTHING_RECORDED),
	)
	.unwrap();
	let (mut stream, _) = split(fed);
	assert_eq!(mbid(stream.as_mut()), Some(1));

	let logged: Value = serde_json::from_str(fs::read_to_string(log).unwrap().trim()).unwrap();

	assert_eq!(logged["shown_at"], SHOWN_AT);
}

#[test]
fn asking_goes_through_the_terminal_the_feed_was_given() {
	let (_keyboard, term): (_, Term) = typing("n").expect("the keystroke is typed");
	let island = IslandArg { ask: true, ..arg() };
	let (mut stream, _) = split(
		feed(
			&crowded(&[true, true]),
			&island,
			Log::off(),
			clock(),
			term,
			Path::new(NOTHING_RECORDED),
		)
		.unwrap(),
	);

	let first = stream.next(&Skip::default()).unwrap().unwrap();
	let second = stream.next(&Skip::default()).unwrap().unwrap();

	assert_eq!(island_origin(&first.origin)["stay"], true);
	assert_eq!(island_origin(&second.origin)["stay"], false);
}
