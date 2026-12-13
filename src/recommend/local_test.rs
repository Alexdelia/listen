use std::fs;

use crate::{
	recommend::{
		local::{self, open, standing},
		test_support::{Ground, on_index_day, publishing_nothing},
	},
	world::test_support::in_memory,
};

const FIRST: &str = "5ecaf4e8-c19d-4756-b697-20b8478b0c8c";

#[test]
fn a_standing_index_is_opened_with_the_declaration_it_serves() {
	let ground = Ground::new("local_open");
	ground.standing_index();
	ground.declare(&format!("[(s: \"{FIRST}\", q: 3, playlist: [])]"));
	let (mut world, heard) = in_memory();
	on_index_day(&mut world);
	publishing_nothing(&mut world);

	let local = open(
		&ground.place(),
		&local::source(
			&ground.place(),
			&world.clock,
			&world.download,
			&world.agent,
			&world.run,
		),
		&mut *world.err,
		&world.term,
	)
	.unwrap();

	assert_eq!(local.entry.len(), 1);
	assert_eq!(local.entry[0].source.to_string(), FIRST);
	assert_eq!(local.index.meta.built, "2026-08-15");
	assert_eq!(heard.err.text(), "");
}

#[test]
fn a_declaration_that_cannot_be_read_stops_the_open_before_the_index() {
	let ground = Ground::new("local_open_unread");
	fs::remove_file(ground.declaration()).unwrap();
	let (world, _heard) = in_memory();

	let error = open(
		&ground.place(),
		&local::source(
			&ground.place(),
			&world.clock,
			&world.download,
			&world.agent,
			&world.run,
		),
		&mut Vec::new(),
		&world.term,
	)
	.err()
	.unwrap();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", ground.declaration().display())
	);
	assert!(!ground.cache().join("index").exists());
}

#[test]
fn a_cache_without_an_index_and_without_a_dump_cannot_build_one() {
	let ground = Ground::new("local_open_nothing");
	let (world, _heard) = in_memory();

	let result = open(
		&ground.place(),
		&local::source(
			&ground.place(),
			&world.clock,
			&world.download,
			&world.agent,
			&world.run,
		),
		&mut Vec::new(),
		&world.term,
	);

	let error = result.err().unwrap();
	assert_eq!(
		error.to_string(),
		"failed to execute rsync\nno reply left for rsync"
	);
	assert_eq!(
		error.help().unwrap().to_string(),
		"rsync reaches the dump, it comes with the nix dev shell"
	);
}

#[test]
fn a_standing_index_is_read_as_it_stands() {
	let ground = Ground::new("local_standing");
	ground.standing_index();
	ground.declare(&format!("[(s: \"{FIRST}\", q: 3, playlist: [])]"));

	let local = standing(&ground.place()).unwrap();

	assert_eq!(local.entry.len(), 1);
	assert_eq!(local.index.meta.built, "2026-08-15");
}

#[test]
fn no_index_as_it_stands_says_how_to_build_one() {
	let ground = Ground::new("local_standing_none");

	let error = standing(&ground.place()).err().unwrap();

	assert_eq!(error.to_string(), "no index ready to read as it stands");
	assert_eq!(
		error.help().unwrap().to_string(),
		"run once without --json to build or finish it"
	);
}

#[test]
fn a_declaration_that_cannot_be_read_stops_the_standing_read() {
	let ground = Ground::new("local_standing_unread");
	ground.standing_index();
	fs::remove_file(ground.declaration()).unwrap();

	let error = standing(&ground.place()).err().unwrap();

	assert!(error.to_string().starts_with("cannot read "), "{error}");
}

#[test]
fn an_index_that_cannot_be_opened_stops_the_standing_read() {
	let ground = Ground::new("local_standing_bare");
	ground.standing_index();
	fs::write(
		ground.cache().join("index").join("recording.parquet"),
		"not parquet",
	)
	.unwrap();

	let result = standing(&ground.place());

	assert!(result.is_err());
}
