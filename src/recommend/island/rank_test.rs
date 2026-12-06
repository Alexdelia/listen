use std::iter::repeat_n;

use crate::{
	declaration::{Quality, Source},
	recommend::island::{
		cohort::SIZE,
		partition::Island,
		rank::{by_promise, promise},
		seed::{Library, Seed},
		test_support::{cohort, island},
	},
};

const TINY: [usize; 2] = [0, 1];
const WIDE: [usize; 8] = [2, 3, 4, 5, 6, 7, 8, 9];

fn library(quality: &[Quality]) -> Library {
	Library {
		declared: Vec::new(),
		seed: quality
			.iter()
			.map(|&each| Seed {
				listener: Vec::new(),
				mbid: Source::from_bytes([each; 16]),
				quality: each,
			})
			.collect(),
		user: Vec::new(),
	}
}

fn name(island: &[Island]) -> Vec<&str> {
	island.iter().map(|each| each.name.as_str()).collect()
}

fn well_rated_tiny_island_in_a_lesser_library() -> Library {
	let mut quality = vec![3; TINY.len()];
	quality.extend(repeat_n(2, WIDE.len()));
	quality.extend(repeat_n(1, 10));

	library(&quality)
}

#[test]
fn a_small_cohort_cannot_outrank_a_full_one_on_a_handful_of_ratings() {
	let library = well_rated_tiny_island_in_a_lesser_library();
	let (ranked, _) = by_promise(
		vec![island("tiny", &TINY), island("wide", &WIDE)],
		vec![cohort(35), cohort(SIZE)],
		&library,
	);

	assert_eq!(name(&ranked), vec!["wide", "tiny"]);
}

#[test]
fn the_same_island_ranks_higher_once_its_cohort_fills_up() {
	let library = well_rated_tiny_island_in_a_lesser_library();
	let tiny = island("tiny", &TINY);

	assert!(promise(&tiny, SIZE, &library) > promise(&tiny, 35, &library));
}

#[test]
fn a_full_cohort_keeps_the_island_its_q_earned() {
	let library = library(&[4, 4, 1, 1]);
	let (ranked, _) = by_promise(
		vec![island("liked", &[0, 1]), island("meh", &[2, 3])],
		vec![cohort(SIZE), cohort(SIZE)],
		&library,
	);

	assert_eq!(name(&ranked), vec!["liked", "meh"]);
}

#[test]
fn an_island_without_a_cohort_falls_back_to_the_library_mean() {
	let library = library(&[4, 4, 0, 0]);
	let promise = promise(&island("orphan", &[0, 1]), 0, &library);

	assert!(
		(promise - library.quality()).abs() < f32::EPSILON,
		"{promise}"
	);
}

#[test]
fn the_cohort_travels_with_the_island_it_belongs_to() {
	let library = well_rated_tiny_island_in_a_lesser_library();
	let (ranked, cohort) = by_promise(
		vec![island("tiny", &TINY), island("wide", &WIDE)],
		vec![cohort(1), cohort(SIZE)],
		&library,
	);

	assert_eq!(name(&ranked), vec!["wide", "tiny"]);
	assert_eq!(
		cohort.iter().map(Vec::len).collect::<Vec<_>>(),
		vec![SIZE, 1]
	);
}
