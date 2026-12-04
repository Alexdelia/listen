use console::strip_ansi_codes;

use crate::recommend::island::{
	round::Round,
	round_print::print,
	test_support::{LineLimit, found},
};

fn printed(round: &[Round]) -> String {
	let mut out = Vec::new();

	print(round, &mut out).unwrap();

	strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned()
}

#[test]
fn every_island_with_no_candidate_is_named_with_what_it_held() {
	assert_eq!(
		printed(&[Round::of(&found(&[0, 3, 0]), None)]),
		"isl0 no candidate    1 user    2 seed
isl2 no candidate    1 user    2 seed
"
	);
}

#[test]
fn an_island_with_candidates_is_not_printed() {
	assert_eq!(printed(&[Round::of(&found(&[3, 2]), None)]), "");
}

#[test]
fn a_round_that_sets_seeds_aside_says_it_partitions_again() {
	assert_eq!(
		printed(&[Round::of(&found(&[0, 3]), Some(2))]),
		"isl0 no candidate    1 user    2 seed
re-partitioning without 2 seed

"
	);
}

#[test]
fn the_rounds_print_in_order() {
	let round = [
		Round::of(&found(&[0]), Some(2)),
		Round::of(&found(&[3]), None),
	];

	assert_eq!(
		printed(&round),
		"isl0 no candidate    1 user    2 seed
re-partitioning without 2 seed

"
	);
}

#[test]
fn a_writer_that_runs_out_of_room_fails_the_print_wherever_it_stops() {
	let round = [Round::of(&found(&[0, 3, 0]), Some(4))];

	assert_eq!(LineLimit::needed(|out| print(&round, out)), 3);
}
