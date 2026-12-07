use crate::recommend::forecast::profile::Profile;

#[test]
fn the_same_profile_is_fully_redundant_and_a_disjoint_one_not_at_all() {
	let one = Profile::of_strength([(1, 2.0), (2, 1.0)]);
	let same = Profile::of_strength([(1, 4.0), (2, 2.0)]);
	let other = Profile::of_strength([(3, 1.0)]);

	assert!((one.cosine(&same) - 1.0).abs() < 1e-6);
	assert!(one.cosine(&other).abs() < 1e-6);
	assert!(Profile::default().cosine(&one).abs() < 1e-6);
}

#[test]
fn a_profile_overlapping_another_in_part_is_partly_redundant() {
	let one = Profile::of_strength([(1, 1.0), (2, 1.0)]);
	let other = Profile::of_strength([(2, 1.0), (3, 1.0)]);

	assert!((one.cosine(&other) - 0.5).abs() < 1e-6);
}
