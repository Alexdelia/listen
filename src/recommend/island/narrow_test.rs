use std::path::Path;

use crate::{
	args::IslandArg,
	recommend::island::{
		narrow::{narrowed, narrows},
		partition::{Island, Request},
		test_support::{arg, library, source},
	},
};

const NOTHING_RECORDED: &str = "/nonexistent/declarative_listen/recording";

const CROWD: &[u32] = &[0, 1, 2];

fn crowd(size: usize) -> Vec<&'static [u32]> {
	vec![CROWD; size]
}

fn nothing_asked() -> Request {
	Request {
		genre: Vec::new(),
		recording: Vec::new(),
	}
}

fn pinned(name: &str) -> IslandArg {
	IslandArg {
		island: Some(name.to_owned()),
		..arg()
	}
}

fn name(island: &[Island]) -> Vec<&str> {
	island.iter().map(|each| each.name.as_str()).collect()
}

#[test]
fn a_run_asking_for_nothing_in_particular_is_not_narrowed() {
	assert!(!narrows(&arg(), &nothing_asked()));
}

#[test]
fn a_pinned_island_narrows_the_run() {
	assert!(narrows(&pinned("touhou"), &nothing_asked()));
}

#[test]
fn a_requested_recording_narrows_the_run() {
	let request = Request {
		genre: Vec::new(),
		recording: vec![source(1)],
	};

	assert!(narrows(&arg(), &request));
}

#[test]
fn a_requested_genre_narrows_the_run() {
	let request = Request {
		genre: vec!["touhou".to_owned()],
		recording: Vec::new(),
	};

	assert!(narrows(&arg(), &request));
}

#[test]
fn a_requested_recording_becomes_the_island_whatever_the_pin_says() {
	let library = library(&crowd(2), 3);
	let request = Request {
		genre: Vec::new(),
		recording: vec![library.seed[1].mbid],
	};

	let island = narrowed(&library, &arg(), &request, Path::new(NOTHING_RECORDED)).unwrap();

	assert_eq!(name(&island), vec!["1 declared"]);
	assert_eq!(island[0].member, vec![1]);
}

#[test]
fn a_requested_recording_nobody_declared_is_an_error() {
	let library = library(&crowd(2), 3);
	let request = Request {
		genre: Vec::new(),
		recording: vec![source(200)],
	};

	assert!(narrowed(&library, &arg(), &request, Path::new(NOTHING_RECORDED)).is_err());
}

#[test]
fn a_library_without_a_seed_detects_no_island() {
	let library = library(&[], 0);

	assert!(
		narrowed(
			&library,
			&arg(),
			&nothing_asked(),
			Path::new(NOTHING_RECORDED),
		)
		.unwrap()
		.is_empty()
	);
}

#[test]
fn a_pin_keeps_the_detected_islands_whose_name_contains_it() {
	let library = library(&crowd(10), 3);

	let island = narrowed(
		&library,
		&pinned("ISLAND"),
		&nothing_asked(),
		Path::new(NOTHING_RECORDED),
	)
	.unwrap();

	assert_eq!(name(&island), vec!["island 0"]);
}

#[test]
fn a_pin_naming_no_island_says_so_and_what_to_do() {
	let library = library(&crowd(10), 3);

	let error = narrowed(
		&library,
		&pinned("nowhere"),
		&nothing_asked(),
		Path::new(NOTHING_RECORDED),
	)
	.err()
	.unwrap();

	assert_eq!(error.to_string(), "no island named nowhere");
	assert!(
		error
			.help()
			.unwrap()
			.to_string()
			.contains("without --island")
	);
}
