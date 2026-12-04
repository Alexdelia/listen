use crate::{
	declaration::value,
	recommend::forecast::{
		predict::rated,
		test_support::{LOVED, db, fans, mbid, shrunk},
	},
};

const LIKED_SEED: u32 = 0;
const NEAR_LIKED: u32 = 2;
const SILENT_SEED: u32 = 5;

#[test]
fn a_rated_pick_is_judged_without_its_own_declaration() {
	let db = db(
		&[fans(0..5, LIKED_SEED, LOVED), fans(0..5, NEAR_LIKED, LOVED)].concat(),
		&[(LIKED_SEED, 3), (NEAR_LIKED, 0)],
		&[],
	);

	let point = rated(&db, &[(mbid(NEAR_LIKED), 0)]).unwrap();

	assert_eq!(point.len(), 1);
	let judged = point.first().copied().unwrap_or_default();
	assert_eq!(judged.mbid, mbid(NEAR_LIKED));
	assert_eq!(judged.quality, 0);
	assert!(
		(judged.raw - shrunk(value::weight(3), 5)).abs() < 1e-3,
		"{}",
		judged.raw
	);
}

#[test]
fn a_rated_pick_nobody_plays_is_left_out_of_the_calibration() {
	let db = db(
		&fans(0..5, LIKED_SEED, LOVED),
		&[(LIKED_SEED, 3), (SILENT_SEED, 2)],
		&[],
	);

	assert!(rated(&db, &[(mbid(SILENT_SEED), 2)]).unwrap().is_empty());
}

#[test]
fn an_index_without_its_tables_cannot_judge_a_rated_pick() {
	let db = duckdb::Connection::open_in_memory().unwrap();

	assert!(rated(&db, &[(mbid(NEAR_LIKED), 0)]).is_err());
}
