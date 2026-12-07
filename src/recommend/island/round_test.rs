use crate::recommend::island::{round::Round, test_support::found};

#[test]
fn a_round_tells_how_many_candidates_each_island_found() {
	let round = Round::of(&found(&[0, 3]), None);

	let candidate: Vec<usize> = round.island.iter().map(|glance| glance.candidate).collect();

	assert_eq!(candidate, vec![0, 3]);
	assert_eq!(round.next_without, None);
}

#[test]
fn a_round_tells_what_each_island_held() {
	let round = Round::of(&found(&[2]), Some(4));

	let glance = round.island.first().unwrap();

	assert_eq!(glance.name, "isl0");
	assert_eq!(glance.seed, 2);
	assert_eq!(glance.user, 3);
	assert_eq!(round.next_without, Some(4));
}
