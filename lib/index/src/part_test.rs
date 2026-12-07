use std::{fs, time::SystemTime};

use listen_clock::test_support::Manual;

use crate::{
	board::{Board, Planned},
	index::layout::{self, BUCKET},
	part::{bucketed, step},
	progress::Measure,
	test_support::scratch,
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Stage;

impl Planned for Stage {
	type Cost = ();

	fn measure(self, &(): &()) -> Measure {
		Measure::Step(u64::from(BUCKET))
	}

	fn title(self) -> &'static str {
		"part"
	}
}

fn db() -> duckdb::Connection {
	duckdb::Connection::open_in_memory().unwrap()
}

#[test]
fn a_step_writes_what_its_query_selects() {
	let dir = scratch::of("part", "step");
	let into = dir.join("out.parquet");
	let clock = Manual::at(SystemTime::UNIX_EPOCH);
	let board = Board::of(&clock, &[Stage], &()).unwrap();

	step(
		&db(),
		&board,
		Stage,
		&into,
		"select 1 as one",
		false,
		&mut Vec::new(),
	)
	.unwrap();

	assert!(into.exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_step_that_was_already_written_is_not_written_again() {
	let dir = scratch::of("part", "resume");
	let into = dir.join("out.parquet");
	let clock = Manual::at(SystemTime::UNIX_EPOCH);
	let board = Board::of(&clock, &[Stage], &()).unwrap();
	let db = db();
	step(
		&db,
		&board,
		Stage,
		&into,
		"select 1 as one",
		false,
		&mut Vec::new(),
	)
	.unwrap();

	step(
		&db,
		&board,
		Stage,
		&into,
		"select nonexistent_column",
		false,
		&mut Vec::new(),
	)
	.unwrap();

	assert!(into.exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_step_whose_query_fails_fails() {
	let dir = scratch::of("part", "step_failed");
	let into = dir.join("out.parquet");
	let clock = Manual::at(SystemTime::UNIX_EPOCH);
	let board = Board::of(&clock, &[Stage], &()).unwrap();

	let failed = step(
		&db(),
		&board,
		Stage,
		&into,
		"select nonexistent_column",
		false,
		&mut Vec::new(),
	)
	.unwrap_err();

	assert!(
		failed.to_string().contains("nonexistent_column"),
		"{failed}"
	);

	assert!(!into.exists());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_bucketed_part_writes_one_shard_per_bucket() {
	let dir = scratch::of("part", "bucketed");
	let into = dir.join("listen");
	let clock = Manual::at(SystemTime::UNIX_EPOCH);
	let board = Board::of(&clock, &[Stage], &()).unwrap();

	bucketed(
		&db(),
		&board,
		Stage,
		&into,
		&|bucket| format!("select {bucket} as bucket"),
		false,
		&mut Vec::new(),
	)
	.unwrap();

	for bucket in 0..BUCKET {
		assert!(into.join(layout::shard(bucket)).exists(), "{bucket}");
	}
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_bucketed_part_leaves_the_shards_it_already_wrote_alone() {
	let dir = scratch::of("part", "bucketed_resume");
	let into = dir.join("listen");
	let clock = Manual::at(SystemTime::UNIX_EPOCH);
	let board = Board::of(&clock, &[Stage], &()).unwrap();
	let db = db();
	bucketed(
		&db,
		&board,
		Stage,
		&into,
		&|bucket| format!("select {bucket} as bucket"),
		false,
		&mut Vec::new(),
	)
	.unwrap();

	bucketed(
		&db,
		&board,
		Stage,
		&into,
		&|_| "select nonexistent_column".to_owned(),
		false,
		&mut Vec::new(),
	)
	.unwrap();

	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_bucketed_part_whose_directory_cannot_be_created_says_where() {
	let dir = scratch::of("part", "bucketed_blocked");
	let file = dir.join("file");
	fs::write(&file, b"in the way").unwrap();
	let clock = Manual::at(SystemTime::UNIX_EPOCH);
	let board = Board::of(&clock, &[Stage], &()).unwrap();

	let failed = bucketed(
		&db(),
		&board,
		Stage,
		&file.join("listen"),
		&|_| "select 1 as one".to_owned(),
		false,
		&mut Vec::new(),
	)
	.unwrap_err();

	assert_eq!(
		failed.to_string(),
		format!("cannot create {}", file.join("listen").display())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_bucketed_part_whose_query_fails_fails() {
	let dir = scratch::of("part", "bucketed_failed");
	let clock = Manual::at(SystemTime::UNIX_EPOCH);
	let board = Board::of(&clock, &[Stage], &()).unwrap();

	let failed = bucketed(
		&db(),
		&board,
		Stage,
		&dir.join("listen"),
		&|_| "select nonexistent_column".to_owned(),
		false,
		&mut Vec::new(),
	)
	.unwrap_err();

	assert!(
		failed.to_string().contains("nonexistent_column"),
		"{failed}"
	);

	fs::remove_dir_all(&dir).unwrap();
}
