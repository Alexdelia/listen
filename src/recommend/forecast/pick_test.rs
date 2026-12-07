use crate::{
	declaration::Quality,
	recommend::forecast::{
		pick::picked,
		predict::{self, Scored},
		test_support::{LOVED, db, fans, mbid},
	},
};

const LIKED_SEED: u32 = 0;
const AVOIDED_SEED: u32 = 1;
const CANDIDATE: u32 = 2;

fn declared() -> [(u32, Quality); 2] {
	[(LIKED_SEED, 3), (AVOIDED_SEED, 0)]
}

fn candidate_db() -> duckdb::Connection {
	db(
		&[
			fans(0..5, LIKED_SEED, LOVED),
			fans(5..10, AVOIDED_SEED, LOVED),
			fans(0..10, CANDIDATE, LOVED),
		]
		.concat(),
		&declared(),
		&[],
	)
}

#[test]
fn an_empty_pool_asks_the_index_nothing() {
	let db = duckdb::Connection::open_in_memory().unwrap();

	assert!(picked(&db, Vec::new()).is_ok_and(|pick| pick.is_empty()));
}

#[test]
fn a_judged_candidate_becomes_a_pick_with_its_expected_rating_and_what_it_is_near() {
	let db = candidate_db();
	let scored = predict::candidates(&db).unwrap();
	let raw = scored[0].raw;
	let support = scored[0].support;

	let pick = picked(&db, vec![(61.5, scored[0])]).unwrap();

	assert_eq!(pick.len(), 1);
	assert_eq!(pick[0].mbid, mbid(CANDIDATE));
	assert!((pick[0].expected - 61.5).abs() < 1e-4);
	assert!((pick[0].raw - raw).abs() < 1e-4);
	assert_eq!(pick[0].support, support);
	assert_eq!(pick[0].near.len(), 2);
}

#[test]
fn a_candidate_the_index_links_to_nothing_is_a_pick_near_nothing() {
	let db = candidate_db();
	let stranger = Scored {
		mbid: mbid(99),
		raw: 70.0,
		recording_id: 99,
		support: 5,
	};

	let pick = picked(&db, vec![(70.0, stranger)]).unwrap();

	assert_eq!(pick.len(), 1);
	assert!(pick[0].near.is_empty());
}

#[test]
fn an_index_that_cannot_profile_the_pool_fails_the_pick() {
	let db = duckdb::Connection::open_in_memory().unwrap();
	let stranger = Scored {
		mbid: mbid(99),
		raw: 70.0,
		recording_id: 99,
		support: 5,
	};

	assert!(picked(&db, vec![(70.0, stranger)]).is_err());
}
