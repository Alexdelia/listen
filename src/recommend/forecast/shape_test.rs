use crate::{
	declaration::{Quality, Source},
	recommend::forecast::{
		predict::{self, Scored},
		shape::{NEAR, of},
		test_support::{LOVED, db, fans, mbid},
	},
};

const LIKED_SEED: u32 = 0;
const AVOIDED_SEED: u32 = 1;
const NEUTRAL_SEED: u32 = 2;
const CANDIDATE: u32 = 3;
const SECOND_LIKED_SEED: u32 = 4;
const THIRD_LIKED_SEED: u32 = 5;

#[test]
fn a_candidate_is_near_what_its_listeners_love_strongest_pull_first_neutral_left_out() {
	let db = db(
		&[
			fans(0..5, LIKED_SEED, LOVED),
			fans(5..10, AVOIDED_SEED, LOVED),
			fans(0..2, NEUTRAL_SEED, LOVED),
			fans(0..10, CANDIDATE, LOVED),
		]
		.concat(),
		&[(LIKED_SEED, 3), (AVOIDED_SEED, 0), (NEUTRAL_SEED, 1)],
		&[],
	);
	let pool: Vec<Scored> = predict::candidates(&db).unwrap();

	let shaped = of(&db, &pool).unwrap();
	let near: Vec<(Source, Quality)> = shaped.values().next().map_or_else(Vec::new, |found| {
		found
			.near
			.iter()
			.map(|each| (each.mbid, each.quality))
			.collect()
	});

	assert_eq!(near, vec![(mbid(AVOIDED_SEED), 0), (mbid(LIKED_SEED), 3)]);
}

#[test]
fn a_candidate_is_near_no_more_than_the_closest_few() {
	let db = db(
		&[
			fans(0..10, LIKED_SEED, LOVED),
			fans(0..8, SECOND_LIKED_SEED, LOVED),
			fans(0..6, THIRD_LIKED_SEED, LOVED),
			fans(0..4, AVOIDED_SEED, LOVED),
			fans(0..10, CANDIDATE, LOVED),
		]
		.concat(),
		&[
			(LIKED_SEED, 3),
			(SECOND_LIKED_SEED, 3),
			(THIRD_LIKED_SEED, 3),
			(AVOIDED_SEED, 0),
		],
		&[],
	);
	let pool = predict::candidates(&db).unwrap();

	let shaped = of(&db, &pool).unwrap();

	assert_eq!(
		shaped.values().next().map(|found| found.near.len()),
		Some(NEAR)
	);
}

#[test]
fn an_empty_pool_has_no_profile() {
	let db = db(&fans(0..5, LIKED_SEED, LOVED), &[(LIKED_SEED, 3)], &[]);

	assert!(of(&db, &[]).unwrap().is_empty());
}

#[test]
fn an_index_that_cannot_answer_fails_the_profile() {
	let db = duckdb::Connection::open_in_memory().unwrap();

	assert!(of(&db, &[]).is_err());
}
