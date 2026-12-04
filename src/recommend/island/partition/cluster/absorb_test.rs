use crate::recommend::island::partition::cluster::{
	absorb::small, similarity::similarity, test_support::seeded,
};

#[test]
fn a_single_community_is_left_alone() {
	let mut label = vec![0, 0];
	let seed = seeded(&[&[1], &[2]]);
	small(&mut label, &similarity(&seed, 3), 10);

	assert_eq!(label, vec![0, 0]);
}

#[test]
fn a_community_below_the_minimum_joins_the_nearest_one() {
	let seed = seeded(&[&[1, 2, 3], &[1, 2, 3], &[7, 8], &[7, 8], &[1, 2, 3, 9]]);
	let mut label = vec![0, 0, 1, 1, 2];
	small(&mut label, &similarity(&seed, 10), 2);

	assert_eq!(label, vec![0, 0, 1, 1, 0]);
}

#[test]
fn a_community_similar_to_nothing_joins_the_largest_one() {
	let seed = seeded(&[&[1, 2], &[1, 2], &[1, 2], &[5, 6], &[9]]);
	let mut label = vec![0, 0, 0, 1, 2];
	small(&mut label, &similarity(&seed, 10), 2);

	assert_eq!(label, vec![0; 5]);
}

#[test]
fn the_lowest_community_wins_between_two_equally_large_ones() {
	let seed = seeded(&[&[1], &[2], &[3], &[4], &[5], &[6], &[7]]);
	let mut label = vec![0, 0, 0, 1, 1, 1, 2];
	small(&mut label, &similarity(&seed, 8), 2);

	assert_eq!(label, vec![0, 0, 0, 1, 1, 1, 0]);
}

#[test]
fn the_smallest_community_goes_first_and_the_lowest_one_among_equals() {
	let seed = seeded(&[&[1], &[2], &[3], &[4], &[5]]);
	let mut label = vec![0, 0, 0, 1, 2];
	small(&mut label, &similarity(&seed, 8), 2);

	assert_eq!(label, vec![0; 5]);
}

#[test]
fn a_node_follows_the_peers_already_moved_out_of_its_community() {
	let seed = seeded(&[
		&[1, 2, 3],
		&[1, 2, 3],
		&[30],
		&[31],
		&[32],
		&[33],
		&[1, 2, 15],
		&[15],
		&[1, 2, 3],
	]);
	let mut label = vec![0, 0, 1, 1, 1, 1, 2, 2, 0];
	small(&mut label, &similarity(&seed, 40), 3);

	assert_eq!(label, vec![0, 0, 1, 1, 1, 1, 0, 0, 0]);
}

#[test]
fn communities_all_large_enough_are_left_alone() {
	let seed = seeded(&[&[1], &[2], &[3], &[4]]);
	let mut label = vec![0, 0, 1, 1];
	small(&mut label, &similarity(&seed, 5), 2);

	assert_eq!(label, vec![0, 0, 1, 1]);
}
