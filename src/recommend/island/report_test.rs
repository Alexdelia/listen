use crate::recommend::island::{
	cohort,
	report::{Cohort, Spread, TOP, spread},
};

fn member(weight: &[f32]) -> Vec<cohort::Member> {
	weight
		.iter()
		.zip(0..)
		.map(|(weight, user)| cohort::Member {
			user,
			weight: *weight,
			liked_seed: u32::try_from(user).unwrap_or_default() + 1,
		})
		.collect()
}

#[test]
fn the_cohort_summary_keeps_only_the_heaviest_members() {
	let weight: Vec<f32> = (0..25u8).rev().map(f32::from).collect();
	let cohort = Cohort::of(&member(&weight));

	assert_eq!(cohort.size, 25);
	assert_eq!(cohort.top.len(), TOP);
	assert!((cohort.top[0].weight - 24.0).abs() < f32::EPSILON);
}

#[test]
fn the_median_of_an_even_count_is_the_lower_middle() {
	assert_eq!(
		spread(vec![4u32, 1, 3, 2], Ord::cmp),
		Some(Spread {
			min: 1,
			median: 2,
			max: 4
		})
	);
}

#[test]
fn the_median_of_an_odd_count_is_the_middle() {
	assert_eq!(
		spread(vec![5u32, 1, 3], Ord::cmp),
		Some(Spread {
			min: 1,
			median: 3,
			max: 5
		})
	);
}

#[test]
fn an_empty_cohort_has_no_spread() {
	let cohort = Cohort::of(&[]);

	assert_eq!(cohort.size, 0);
	assert!(cohort.weight.is_none() && cohort.liked_seed.is_none());
}
