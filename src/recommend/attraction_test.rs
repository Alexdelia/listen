use std::ops::Range;

use listen_index::user_stat::stat;

use crate::{
	declaration::value,
	recommend::{
		attraction::{ADOPT_MAX_PLAY, VALUE, WEIGHT, declare},
		test_support::Scratch,
	},
};

const ROW_LIMIT: usize = 10000;

struct Stat {
	center: f32,
	high: f32,
	low: f32,
}

fn db() -> duckdb::Connection {
	let db = duckdb::Connection::open_in_memory().unwrap();
	declare(&db).unwrap();

	db
}

fn stat_of(db: &duckdb::Connection, library: &[(u32, u32)]) -> Stat {
	let values = library
		.iter()
		.map(|&(plays, recording)| format!("(0, {plays}, {recording})"))
		.collect::<Vec<_>>()
		.join(",");

	db.query_row(
		&format!(
			"select center, low, high from ({stat})",
			stat = stat(&format!(
				"(select t.user_id, t.plays \
					from (values {values}) as t(user_id, plays, recording) \
					join range({ROW_LIMIT}) as r on r.range < t.recording)"
			))
		),
		[],
		|row| {
			Ok(Stat {
				center: row.get(0).unwrap(),
				high: row.get(2).unwrap(),
				low: row.get(1).unwrap(),
			})
		},
	)
	.unwrap()
}

fn value(db: &duckdb::Connection, plays: u32, stat: &Stat) -> f32 {
	db.query_row(
		&format!(
			"select {VALUE}({plays}, {center}, {low}, {high})::float",
			center = stat.center,
			low = stat.low,
			high = stat.high,
		),
		[],
		|row| row.get(0),
	)
	.unwrap()
}

fn value_list(db: &duckdb::Connection, plays: Range<u32>, stat: &Stat) -> Vec<f32> {
	db.prepare(&format!(
		"select {VALUE}(plays, {center}, {low}, {high})::float \
			from range({start}, {end}) as t(plays) order by plays",
		center = stat.center,
		low = stat.low,
		high = stat.high,
		start = plays.start,
		end = plays.end,
	))
	.unwrap()
	.query_map([], |row| row.get(0))
	.unwrap()
	.collect::<Result<_, _>>()
	.unwrap()
}

fn neutral() -> f32 {
	f32::from(value::NEUTRAL)
}

fn whale(db: &duckdb::Connection) -> Stat {
	stat_of(db, &[(1, 900), (5, 60), (30, 30), (200, 9), (2000, 1)])
}

fn focused(db: &duckdb::Connection) -> Stat {
	stat_of(db, &[(11, 9), (100, 1)])
}

#[test]
fn a_user_who_repeats_everything_the_same_never_leaves_neutral() {
	let db = db();
	let flat = stat_of(&db, &[(7, 40)]);

	for plays in [1, 7, 500] {
		let value = value(&db, plays, &flat);

		assert!(
			(value - neutral()).abs() < 1e-3,
			"{plays} play reads {value}"
		);
	}
}

#[test]
fn the_single_play_tail_of_a_wide_library_sits_below_neutral() {
	let db = db();

	assert!(value(&db, 1, &whale(&db)) < neutral());
}

#[test]
fn an_inferred_dislike_never_sinks_below_a_declared_one() {
	let db = db();

	assert!(value(&db, 1, &whale(&db)) >= f32::from(value::from_q(0)));
}

#[test]
fn a_much_repeated_recording_of_a_wide_library_still_falls_short_of_its_top() {
	let db = db();
	let whale = whale(&db);
	let much = value(&db, 1000, &whale);

	assert!(much > 70.0, "{much}");
	assert!(much < value(&db, 2000, &whale), "{much}");
}

#[test]
fn the_most_repeated_recording_of_a_focused_user_reaches_for_the_top() {
	let db = db();

	assert!(value(&db, 100, &focused(&db)) > 75.0);
}

#[test]
fn the_top_of_a_thin_library_beats_a_middling_entry_of_a_huge_one() {
	let db = db();

	assert!(value(&db, 100, &focused(&db)) > value(&db, 30, &whale(&db)));
}

#[test]
fn two_plays_carry_a_verdict_instead_of_being_dropped() {
	let db = db();
	let whale = whale(&db);

	assert!(value(&db, 2, &whale) > value(&db, 1, &whale));
	assert!(value(&db, 2, &whale) < neutral());
}

#[test]
fn a_neutral_recording_neither_attracts_nor_repels() {
	let db = db();
	let flat = stat_of(&db, &[(4, 40)]);
	let weight: f32 = db
		.query_row(
			&format!(
				"select {WEIGHT}(4, {center}, {low}, {high})::float",
				center = flat.center,
				low = flat.low,
				high = flat.high
			),
			[],
			|row| row.get(0),
		)
		.unwrap();

	assert!(weight.abs() < 1e-3, "{weight}");
}

#[test]
fn a_recording_tried_a_couple_of_times_and_dropped_repels_whoever_tried_it() {
	let db = db();

	for stat in [
		whale(&db),
		focused(&db),
		stat_of(&db, &[(1, 900), (50, 10)]),
	] {
		for plays in 1..=3 {
			let value = value(&db, plays, &stat);

			assert!(value < neutral(), "{plays} play reads {value}");
		}
	}
}

#[test]
fn the_middle_of_a_huge_library_is_still_a_recording_its_owner_loves() {
	let db = db();
	let middle = value(&db, 100, &whale(&db));

	assert!(middle > 65.0, "{middle}");
}

#[test]
fn adoption_needs_no_more_than_a_dozen_plays_however_hard_a_user_repeats() {
	let db = db();

	for stat in [whale(&db), focused(&db)] {
		let adopted = value(&db, u32::from(ADOPT_MAX_PLAY), &stat);

		assert!(adopted >= neutral(), "{adopted}");
	}
}

#[test]
fn every_repeat_reads_warmer_than_the_one_before() {
	let db = db();

	for stat in [
		whale(&db),
		focused(&db),
		stat_of(&db, &[(1, 900), (50, 10)]),
		stat_of(&db, &[(1, 300), (3, 80), (8, 30), (25, 5)]),
	] {
		let read = value_list(&db, 1..41, &stat);
		assert_eq!(read.len(), 40);

		for (plays, (before, after)) in (1_u32..).zip(read.iter().zip(read.iter().skip(1))) {
			assert!(after >= before, "{plays} play reads {before}, then {after}");
		}
	}
}

#[test]
fn a_library_whose_listening_hides_in_its_tail_keeps_room_above_its_center() {
	let db = db();
	let concentrated = stat_of(&db, &[(1, 900), (50, 10)]);

	assert!(value(&db, 1, &concentrated) < neutral());
	assert!(value(&db, 50, &concentrated) > 80.0);
}

#[test]
fn a_read_only_database_cannot_take_the_macro() {
	let scratch = Scratch::new("attraction_read_only");
	let file = scratch.path().join("read_only.duckdb");
	drop(duckdb::Connection::open(&file).unwrap());
	let config = duckdb::Config::default()
		.access_mode(duckdb::AccessMode::ReadOnly)
		.unwrap();
	let db = duckdb::Connection::open_with_flags(&file, config).unwrap();

	assert!(declare(&db).is_err());
}
