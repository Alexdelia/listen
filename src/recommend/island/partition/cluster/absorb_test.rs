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
