use std::fs;

use crate::{
	declaration::{Entry, Quality},
	recommend::forecast::{
		calibrate::Calibration,
		fit::{calibrated, paired},
		predict::Point,
		test_support::{LOVED, db, fans, mbid},
	},
	test_support::Scratch,
};

const LIKED_SEED: u32 = 0;
const NEAR_LIKED: u32 = 1;

fn declared() -> [(u32, Quality); 2] {
	[(LIKED_SEED, 3), (NEAR_LIKED, 0)]
}

fn local_db() -> duckdb::Connection {
	db(
		&[fans(0..5, LIKED_SEED, LOVED), fans(0..5, NEAR_LIKED, LOVED)].concat(),
		&declared(),
		&[],
	)
}

fn entry() -> Vec<Entry> {
	declared()
		.iter()
		.map(|&(recording, quality)| Entry {
			source: mbid(recording),
			quality,
			playlist: Vec::new(),
		})
		.collect()
}

#[test]
fn the_picks_the_forecast_log_shows_are_rated_by_what_the_listeners_say() {
	let scratch = Scratch::new("fit_logged");
	let island = scratch.path().join("island.jsonl");
	fs::write(
		scratch.path().join("forecast.jsonl"),
		format!(r#"{{"mbid":"{}"}}"#, mbid(NEAR_LIKED)),
	)
	.unwrap();

	let (calibration, point) = calibrated(&local_db(), &entry(), &island, scratch.path()).unwrap();

	assert_eq!(calibration, Calibration::Uncalibrated { rated: 1 });
	assert_eq!(point.len(), 1);
	assert_eq!(point[0].mbid, mbid(NEAR_LIKED));
	assert_eq!(point[0].quality, 0);
}

#[test]
fn the_picks_the_island_log_shows_are_rated_too() {
	let scratch = Scratch::new("fit_island_logged");
	let island = scratch.path().join("island.jsonl");
	fs::write(&island, format!(r#"{{"mbid":"{}"}}"#, mbid(NEAR_LIKED))).unwrap();

	let (calibration, point) = calibrated(&local_db(), &entry(), &island, scratch.path()).unwrap();

	assert_eq!(calibration, Calibration::Uncalibrated { rated: 1 });
	assert_eq!(point.len(), 1);
}

#[test]
fn a_cache_root_with_no_log_rates_nothing() {
	let scratch = Scratch::new("fit_unlogged");
	let island = scratch.path().join("island.jsonl");

	let (calibration, point) = calibrated(&local_db(), &entry(), &island, scratch.path()).unwrap();

	assert_eq!(calibration, Calibration::Uncalibrated { rated: 0 });
	assert!(point.is_empty());
}

#[test]
fn a_forecast_log_that_cannot_be_read_fails_the_fit() {
	let scratch = Scratch::new("fit_unreadable");
	let island = scratch.path().join("island.jsonl");
	fs::create_dir_all(scratch.path().join("forecast.jsonl")).unwrap();

	assert!(calibrated(&local_db(), &entry(), &island, scratch.path()).is_err());
}

#[test]
fn each_point_pairs_its_q_with_its_raw_rating() {
	let point = [
		Point {
			mbid: mbid(0),
			quality: 2,
			raw: 61.0,
		},
		Point {
			mbid: mbid(1),
			quality: 0,
			raw: 12.5,
		},
	];

	assert_eq!(paired(&point), vec![(2, 61.0), (0, 12.5)]);
}
