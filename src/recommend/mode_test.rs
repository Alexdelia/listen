use std::fs;

use crate::{
	recommend::{
		local,
		mode::Mode,
		target::Target,
		test_support::{Ground, on_index_day, publishing_nothing},
	},
	world::test_support::in_memory,
};

const MBID: &str = "beff21d3-88c7-4ee0-8b7a-40b6db22c6d7";

#[test]
fn a_trace_limit_makes_a_trace_and_no_limit_makes_a_walk() {
	assert!(matches!(Mode::of(Some(7)), Mode::Trace { limit: 7 }));
	assert!(matches!(Mode::of(None), Mode::Interactive));
}

#[test]
fn a_walk_logs_what_it_shows_to_the_path_it_is_given() {
	let ground = Ground::new("mode_log_walk");
	let path = ground.scratch().join("shown.jsonl");

	let log = Mode::Interactive.log(path.clone());
	log.append(&"shown").unwrap();

	assert_eq!(fs::read_to_string(path).unwrap(), "\"shown\"\n");
}

#[test]
fn a_trace_logs_nothing() {
	let ground = Ground::new("mode_log_trace");
	let path = ground.scratch().join("shown.jsonl");

	Mode::Trace { limit: 3 }
		.log(path.clone())
		.append(&"shown")
		.unwrap();

	assert!(!path.exists());
}

#[test]
fn a_walk_opens_an_index_that_is_already_up_to_date() {
	let ground = Ground::new("mode_open_walk");
	ground.standing_index();
	let (mut world, heard) = in_memory();
	on_index_day(&mut world);
	publishing_nothing(&mut world);

	let local = Mode::Interactive
		.open(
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

	assert!(local.entry.is_empty());
	assert_eq!(local.index.meta.built, "2026-08-15");
	assert_eq!(heard.err.text(), "");
}

#[test]
fn a_trace_opens_the_index_as_it_stands() {
	let ground = Ground::new("mode_open_trace");
	ground.standing_index();
	let (world, _heard) = in_memory();

	let local = Mode::Trace { limit: 3 }
		.open(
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
		.unwrap();

	assert_eq!(local.index.meta.built, "2026-08-15");
}

#[test]
fn a_trace_without_an_index_says_how_to_build_one() {
	let ground = Ground::new("mode_open_trace_bare");
	let (world, _heard) = in_memory();

	let error = Mode::Trace { limit: 3 }
		.open(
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

	assert_eq!(error.to_string(), "no index ready to read as it stands");
}

#[test]
fn a_walk_names_its_target_after_asking_the_cache() {
	let ground = Ground::new("mode_target_walk");
	let (world, _heard) = in_memory();

	let target = Mode::Interactive
		.target(
			&ground.place(),
			&world.term,
			&mut Vec::new(),
			Some("alexdelia"),
		)
		.unwrap();

	assert!(matches!(target, Target::Username(name) if name == "alexdelia"));
	assert_eq!(
		fs::read_to_string(ground.cache().join("username")).unwrap(),
		"alexdelia"
	);
}

#[test]
fn a_trace_names_its_target_as_given_and_touches_no_cache() {
	let ground = Ground::new("mode_target_trace");
	let (world, _heard) = in_memory();

	let target = Mode::Trace { limit: 3 }
		.target(&ground.place(), &world.term, &mut Vec::new(), Some(MBID))
		.unwrap();

	assert!(matches!(target, Target::Artist(_)));
	assert!(!ground.cache().join("username").exists());
}
