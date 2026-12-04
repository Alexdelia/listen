use std::path::Path;

use crate::{
	args::{GRANULARITY, POPULARITY_DAMP},
	recommend::island::{
		converge::{Converged, narrowed, of, raise, settled},
		partition::{self, Island},
		score::{Backing, Tuning},
		seed::load,
		test_support::{crowded, found, island},
	},
};

const NOTHING_RECORDED: &str = "/nonexistent/declarative_listen/recording";

const TUNING: Tuning = Tuning {
	allow_known_artist: false,
	backing: Backing::Head,
	damp: POPULARITY_DAMP,
};

fn converge(served: &[bool]) -> Converged {
	let local = crowded(served);
	let library = load(&local.entry, &local.index).unwrap();

	of(
		&local.index,
		&library,
		&partition::terrain(&library, Path::new(NOTHING_RECORDED)),
		GRANULARITY,
		TUNING,
	)
	.unwrap()
}

fn candidate(converged: &Converged) -> Vec<usize> {
	converged.found.candidate.iter().map(Vec::len).collect()
}

fn without(converged: &Converged) -> Vec<Option<usize>> {
	converged
		.round
		.iter()
		.map(|round| round.next_without)
		.collect()
}

#[test]
fn a_narrowed_run_records_one_round_and_keeps_only_islands_with_candidates() {
	let converged = narrowed(found(&[0, 3]));

	assert_eq!(converged.round.len(), 1);
	assert_eq!(converged.round[0].island.len(), 2);
	assert_eq!(converged.found.island.len(), 1);
}

#[test]
fn a_library_without_a_seed_converges_on_nothing_in_one_round() {
	let converged = converge(&[]);

	assert!(converged.found.island.is_empty());
	assert_eq!(without(&converged), vec![None]);
}

#[test]
fn crowds_that_all_have_a_candidate_converge_in_one_round() {
	let converged = converge(&[true, true]);

	assert_eq!(candidate(&converged), vec![1, 1]);
	assert_eq!(without(&converged), vec![None]);
}

#[test]
fn a_crowd_with_no_candidate_is_left_out_and_the_others_are_partitioned_again() {
	let converged = converge(&[false, true]);

	assert_eq!(candidate(&converged), vec![1]);
	assert_eq!(without(&converged), vec![Some(10), None]);
}

#[test]
fn when_every_crowd_is_barren_nothing_is_left_after_one_round() {
	let converged = converge(&[false]);

	assert!(converged.found.island.is_empty());
	assert_eq!(without(&converged), vec![None]);
}

#[test]
fn islands_without_candidates_are_dropped_once_the_last_round_is_reached() {
	let converged = converge(&[false, false]);

	assert!(converged.found.island.is_empty());
	assert_eq!(without(&converged), vec![None]);
}

#[test]
fn raised_islands_come_back_ranked_with_their_cohort_and_candidates() {
	let local = crowded(&[true, false]);
	let library = load(&local.entry, &local.index).unwrap();
	let seed: Vec<usize> = (0..10).collect();
	let other: Vec<usize> = (10..20).collect();

	let found = raise(
		&local.index,
		&library,
		vec![island("barren", &other), island("served", &seed)],
		TUNING,
	)
	.unwrap();

	assert_eq!(found.island.len(), 2);
	assert_eq!(found.cohort.len(), 2);
	assert_eq!(found.candidate.len(), 2);
	assert_eq!(found.candidate.iter().map(Vec::len).sum::<usize>(), 1);
}

#[test]
fn an_index_that_cannot_score_candidates_fails_the_run() {
	let local = crowded(&[true]);
	let library = load(&local.entry, &local.index).unwrap();
	local
		.index
		.db
		.execute_batch("drop table recording_artist;")
		.unwrap();

	let list: Vec<Island> = vec![island("served", &[0])];

	assert!(raise(&local.index, &library, list, TUNING).is_err());
	assert!(
		of(
			&local.index,
			&library,
			&partition::terrain(&library, Path::new(NOTHING_RECORDED)),
			GRANULARITY,
			TUNING
		)
		.is_err()
	);
}

#[test]
fn the_third_round_is_the_last_whatever_is_left() {
	assert!(settled(2, 1, 0, 100));
	assert!(!settled(1, 1, 0, 100));
}

#[test]
fn barren_islands_holding_no_seed_settle_the_run() {
	assert!(settled(0, 0, 0, 100));
	assert!(!settled(0, 1, 0, 100));
}

#[test]
fn a_run_stops_once_the_seeds_set_aside_are_all_the_library_has() {
	assert!(settled(0, 4, 6, 10));
	assert!(!settled(0, 4, 5, 10));
}
