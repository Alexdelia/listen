use crate::{
	declaration::{Q, value},
	recommend::forecast::{
		predict::{MIN_SUPPORT, NEUTRAL_PRIOR, Scored, candidates, rated},
		test_support::{self, LOVED, ONCE, fans, mbid},
	},
};

const LIKED_SEED: u32 = 0;
const AVOIDED_SEED: u32 = 1;
const NEAR_LIKED: u32 = 2;
const NEAR_AVOIDED: u32 = 3;
const OTHER: u32 = 4;
const SILENT_SEED: u32 = 5;

fn raw(scored: &[Scored], recording: u32) -> Option<f32> {
	scored
		.iter()
		.find(|scored| scored.mbid == mbid(recording))
		.map(|scored| scored.raw)
}

fn shrunk(weight: f32, loving_fan: u16) -> f32 {
	let mass = f32::from(loving_fan).sqrt();

	weight.mul_add(50.0 * mass / (mass + NEUTRAL_PRIOR), 50.0)
}

fn served(
	listen: &[Vec<(u32, u32, u16)>],
	declared: &[(u32, Q)],
	shared: &[(u32, u32)],
) -> Vec<Scored> {
	candidates(&test_support::db(&listen.concat(), declared, shared)).unwrap()
}

#[test]
fn a_q0_neighbour_pulls_a_candidate_under_one_an_equal_q3_neighbour_lifts() {
	let scored = served(
		&[
			fans(0..5, LIKED_SEED, LOVED),
			fans(0..5, NEAR_LIKED, LOVED),
			fans(5..10, AVOIDED_SEED, LOVED),
			fans(5..10, NEAR_AVOIDED, LOVED),
		],
		&[(LIKED_SEED, 3), (AVOIDED_SEED, 0)],
		&[],
	);

	let liked = raw(&scored, NEAR_LIKED).unwrap_or_default();
	let avoided = raw(&scored, NEAR_AVOIDED).unwrap_or(100.0);

	assert!(
		(liked - shrunk(value::weight(3), 5)).abs() < 1e-3,
		"{liked}"
	);
	assert!(
		(avoided - shrunk(value::weight(0), 5)).abs() < 1e-3,
		"{avoided}"
	);
}

#[test]
fn a_candidate_few_listeners_back_sits_closer_to_neutral_than_one_many_back() {
	let scored = served(
		&[
			fans(0..40, LIKED_SEED, LOVED),
			fans(0..5, NEAR_LIKED, LOVED),
			fans(0..40, OTHER, LOVED),
		],
		&[(LIKED_SEED, 3)],
		&[],
	);

	let few = raw(&scored, NEAR_LIKED).unwrap_or(100.0);
	let many = raw(&scored, OTHER).unwrap_or_default();

	assert!(50.0 < few && few < many, "{few} {many}");
}

#[test]
fn listeners_who_tried_a_candidate_once_pull_it_down() {
	let scored = served(
		&[
			fans(0..8, LIKED_SEED, LOVED),
			fans(0..5, NEAR_LIKED, LOVED),
			fans(5..8, NEAR_LIKED, ONCE),
			fans(0..5, OTHER, LOVED),
		],
		&[(LIKED_SEED, 3)],
		&[],
	);

	let tried = raw(&scored, NEAR_LIKED).unwrap_or(100.0);
	let kept = raw(&scored, OTHER).unwrap_or_default();

	assert!(tried < kept, "{tried} {kept}");
}

#[test]
fn a_candidate_short_of_min_support_is_left_out() {
	let short = MIN_SUPPORT - 1;
	let scored = served(
		&[
			fans(0..5, LIKED_SEED, LOVED),
			fans(0..short, NEAR_LIKED, LOVED),
		],
		&[(LIKED_SEED, 3)],
		&[],
	);

	assert_eq!(raw(&scored, NEAR_LIKED), None);
}

#[test]
fn a_declared_recording_is_never_a_candidate() {
	let scored = served(
		&[fans(0..5, LIKED_SEED, LOVED), fans(0..5, NEAR_LIKED, LOVED)],
		&[(LIKED_SEED, 3)],
		&[],
	);

	assert_eq!(raw(&scored, LIKED_SEED), None);
}

#[test]
fn a_candidate_by_a_declared_artist_is_left_out() {
	let scored = served(
		&[fans(0..5, LIKED_SEED, LOVED), fans(0..5, NEAR_LIKED, LOVED)],
		&[(LIKED_SEED, 3)],
		&[(NEAR_LIKED, LIKED_SEED)],
	);

	assert_eq!(raw(&scored, NEAR_LIKED), None);
}

#[test]
fn only_the_best_recording_of_an_artist_is_kept() {
	let scored = served(
		&[
			fans(0..10, LIKED_SEED, LOVED),
			fans(5..10, AVOIDED_SEED, LOVED),
			fans(0..5, NEAR_LIKED, LOVED),
			fans(0..10, OTHER, LOVED),
		],
		&[(LIKED_SEED, 3), (AVOIDED_SEED, 0)],
		&[(OTHER, NEAR_LIKED)],
	);

	assert!(raw(&scored, NEAR_LIKED).is_some());
	assert_eq!(raw(&scored, OTHER), None);
}

#[test]
fn a_candidate_only_strangers_love_is_never_scored() {
	let scored = served(
		&[fans(0..5, LIKED_SEED, LOVED), fans(5..10, OTHER, LOVED)],
		&[(LIKED_SEED, 3)],
		&[],
	);

	assert_eq!(raw(&scored, OTHER), None);
}

#[test]
fn a_declaration_nobody_in_the_index_plays_changes_nothing() {
	let listen = [fans(0..5, LIKED_SEED, LOVED), fans(0..5, NEAR_LIKED, LOVED)];
	let without = served(&listen, &[(LIKED_SEED, 3)], &[]);
	let with = served(&listen, &[(LIKED_SEED, 3), (SILENT_SEED, 0)], &[]);

	assert_eq!(raw(&without, NEAR_LIKED), raw(&with, NEAR_LIKED));
}

#[test]
fn a_rated_pick_is_judged_without_its_own_declaration() {
	let db = test_support::db(
		&[fans(0..5, LIKED_SEED, LOVED), fans(0..5, NEAR_LIKED, LOVED)].concat(),
		&[(LIKED_SEED, 3), (NEAR_LIKED, 0)],
		&[],
	);

	let point = rated(&db, &[(mbid(NEAR_LIKED), 0)]).unwrap();

	assert_eq!(point.len(), 1);
	let judged = point.first().copied().unwrap_or_default();
	assert_eq!(judged.mbid, mbid(NEAR_LIKED));
	assert_eq!(judged.q, 0);
	assert!(
		(judged.raw - shrunk(value::weight(3), 5)).abs() < 1e-3,
		"{}",
		judged.raw
	);
}

#[test]
fn a_rated_pick_nobody_plays_is_left_out_of_the_calibration() {
	let db = test_support::db(
		&fans(0..5, LIKED_SEED, LOVED),
		&[(LIKED_SEED, 3), (SILENT_SEED, 2)],
		&[],
	);

	assert!(rated(&db, &[(mbid(SILENT_SEED), 2)]).unwrap().is_empty());
}
