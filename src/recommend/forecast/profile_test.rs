use crate::{
	declaration::{Q, Source},
	recommend::forecast::{
		predict::{self, Scored},
		profile::{Profile, of},
		test_support::{self, LOVED, fans, mbid},
	},
};

const LIKED_SEED: u32 = 0;
const AVOIDED_SEED: u32 = 1;
const NEUTRAL_SEED: u32 = 2;
const CANDIDATE: u32 = 3;

#[test]
fn the_same_profile_is_fully_redundant_and_a_disjoint_one_not_at_all() {
	let one = Profile::of_strength([(1, 2.0), (2, 1.0)]);
	let same = Profile::of_strength([(1, 4.0), (2, 2.0)]);
	let other = Profile::of_strength([(3, 1.0)]);

	assert!((one.cosine(&same) - 1.0).abs() < 1e-6);
	assert!(one.cosine(&other).abs() < 1e-6);
	assert!(Profile::default().cosine(&one).abs() < 1e-6);
}

#[test]
fn a_candidate_is_near_what_its_listeners_love_strongest_pull_first_neutral_left_out() {
	let db = test_support::db(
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

	let shape = of(&db, &pool).unwrap();
	let near: Vec<(Source, Q)> = shape
		.values()
		.next()
		.map(|shape| shape.near.iter().map(|near| (near.mbid, near.q)).collect())
		.unwrap_or_default();

	assert_eq!(near, vec![(mbid(AVOIDED_SEED), 0), (mbid(LIKED_SEED), 3)]);
}

#[test]
fn an_empty_pool_has_no_profile() {
	let db = test_support::db(&fans(0..5, LIKED_SEED, LOVED), &[(LIKED_SEED, 3)], &[]);

	assert!(of(&db, &[]).unwrap().is_empty());
}
