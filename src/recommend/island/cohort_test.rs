use crate::{
	declaration::Source,
	recommend::island::{
		cohort::{Member, SIZE, of},
		partition::Island,
		seed::{Library, Listener, Seed},
		test_support::island as named,
	},
};

fn seed(quality: u8, listener: impl Iterator<Item = (u32, f32)>) -> Seed {
	Seed {
		listener: listener
			.map(|(user, weight)| Listener { user, weight })
			.collect(),
		mbid: Source::from_bytes([quality; 16]),
		quality,
	}
}

fn island(member: &[usize]) -> Island {
	named("test", member)
}

fn library_of(seed: Vec<Seed>, user: usize) -> Library {
	Library {
		declared: Vec::new(),
		seed,
		user: (0..i64::try_from(user).unwrap_or_default()).collect(),
	}
}

fn library(seed_list: &[(u8, &[u32])], user: usize) -> Library {
	library_of(
		seed_list
			.iter()
			.map(|&(quality, listener)| seed(quality, listener.iter().map(|&one| (one, 1.0))))
			.collect(),
		user,
	)
}

fn weighted(seed_list: &[(u8, &[(u32, f32)])], user: usize) -> Library {
	library_of(
		seed_list
			.iter()
			.map(|&(quality, listener)| seed(quality, listener.iter().copied()))
			.collect(),
		user,
	)
}

#[test]
fn a_user_who_shares_a_liked_seed_joins_the_cohort() {
	let library = library(&[(4, &[0, 1])], 4);
	let cohort = of(&library, &island(&[0]), SIZE);

	assert_eq!(cohort.len(), 2);
}

#[test]
fn a_user_who_shares_nothing_stays_out() {
	let library = library(&[(4, &[0])], 4);
	let cohort = of(&library, &island(&[0]), SIZE);

	assert_eq!(
		cohort.iter().map(|member| member.user).collect::<Vec<_>>(),
		vec![0]
	);
}

#[test]
fn a_neutral_seed_recruits_nobody() {
	let library = library(&[(1, &[0, 1, 2])], 4);

	assert!(of(&library, &island(&[0]), SIZE).is_empty());
}

#[test]
fn a_disliked_seed_cannot_pull_a_user_in() {
	let library = library(&[(0, &[0, 1])], 4);

	assert!(of(&library, &island(&[0]), SIZE).is_empty());
}

#[test]
fn a_disliked_seed_pushes_a_user_out_of_a_cohort_it_would_have_joined() {
	let library = library(&[(2, &[0, 1]), (0, &[0])], 4);
	let cohort = of(&library, &island(&[0, 1]), SIZE);

	assert_eq!(
		cohort.iter().map(|member| member.user).collect::<Vec<_>>(),
		vec![1]
	);
}

#[test]
fn the_rarest_seed_carries_the_most_affinity() {
	let library = library(&[(4, &[0]), (4, &[1, 2, 3])], 4);
	let cohort = of(&library, &island(&[0, 1]), SIZE);

	assert_eq!(cohort.first().map(|member| member.user), Some(0));
}

#[test]
fn the_cohort_is_capped_at_its_size() {
	let library = library(&[(4, &[0, 1, 2, 3])], 8);

	assert_eq!(of(&library, &island(&[0]), 2).len(), 2);
}

#[test]
fn the_cohort_comes_back_ordered_by_affinity() {
	let library = library(&[(4, &[0, 1]), (4, &[1])], 4);
	let cohort = of(&library, &island(&[0, 1]), SIZE);

	assert!(
		cohort
			.windows(2)
			.all(|pair| matches!(pair, [left, right] if left.weight >= right.weight))
	);
}

#[test]
fn a_listener_who_merely_brushed_a_seed_carries_less_than_one_who_lives_in_it() {
	let library = weighted(&[(4, &[(0, 0.1), (1, 0.9)])], 4);
	let cohort = of(&library, &island(&[0]), SIZE);

	assert_eq!(cohort.first().map(|member| member.user), Some(1));
	assert!(matches!(cohort.as_slice(), [first, second] if first.weight > second.weight));
}

#[test]
fn a_listener_who_dropped_a_liked_seed_stays_out_of_its_cohort() {
	let library = weighted(&[(4, &[(0, -0.3), (1, 0.8)])], 4);
	let cohort = of(&library, &island(&[0]), SIZE);

	assert_eq!(
		cohort.iter().map(|member| member.user).collect::<Vec<_>>(),
		vec![1]
	);
}

#[test]
fn a_listener_who_dropped_a_disliked_seed_is_not_recruited_by_it() {
	let library = weighted(&[(0, &[(0, -0.3)])], 4);

	assert!(of(&library, &island(&[0]), SIZE).is_empty());
}

#[test]
fn a_shared_dislike_neither_recruits_nor_evicts() {
	let library = weighted(&[(4, &[(0, 0.8)]), (0, &[(0, -0.3), (1, 0.9)])], 4);
	let cohort = of(&library, &island(&[0, 1]), SIZE);

	assert_eq!(
		cohort.iter().map(|member| member.user).collect::<Vec<_>>(),
		vec![0]
	);
}

fn liked_seed(cohort: &[Member], user: i64) -> Option<u32> {
	cohort
		.iter()
		.find(|member| member.user == user)
		.map(|member| member.liked_seed)
}

#[test]
fn every_liked_seed_a_member_played_is_counted() {
	let library = library(&[(4, &[0, 1]), (3, &[0]), (2, &[0])], 4);
	let cohort = of(&library, &island(&[0, 1, 2]), SIZE);

	assert_eq!(liked_seed(&cohort, 0), Some(3));
	assert_eq!(liked_seed(&cohort, 1), Some(1));
}

#[test]
fn a_liked_seed_played_and_dropped_still_counts_as_played() {
	let library = weighted(&[(4, &[(0, 0.8)]), (4, &[(0, -0.3)])], 4);
	let cohort = of(&library, &island(&[0, 1]), SIZE);

	assert_eq!(liked_seed(&cohort, 0), Some(2));
}

#[test]
fn a_neutral_or_disliked_seed_is_not_counted_as_liked() {
	let library = library(&[(4, &[0]), (1, &[0]), (0, &[0])], 4);
	let cohort = of(&library, &island(&[0, 1, 2]), SIZE);

	assert_eq!(liked_seed(&cohort, 0), Some(1));
}

#[test]
fn a_seed_outside_the_island_is_not_counted() {
	let library = library(&[(4, &[0]), (4, &[0])], 4);
	let cohort = of(&library, &island(&[0]), SIZE);

	assert_eq!(liked_seed(&cohort, 0), Some(1));
}

#[test]
fn an_empty_island_has_no_cohort() {
	let library = library(&[(4, &[0, 1])], 4);

	assert!(of(&library, &island(&[]), SIZE).is_empty());
}

#[test]
fn a_listener_the_library_does_not_know_is_ignored() {
	let library = library(&[(4, &[0, 9])], 4);
	let cohort = of(&library, &island(&[0]), SIZE);

	assert_eq!(
		cohort.iter().map(|member| member.user).collect::<Vec<_>>(),
		vec![0]
	);
	assert_eq!(liked_seed(&cohort, 0), Some(1));
}

#[test]
fn a_member_the_library_has_no_seed_for_is_ignored() {
	let library = library(&[(4, &[0, 1])], 4);

	assert_eq!(of(&library, &island(&[0, 5]), SIZE).len(), 2);
}

#[test]
fn a_seed_nobody_listened_to_recruits_nobody() {
	let library = library(&[(4, &[])], 4);

	assert!(of(&library, &island(&[0]), SIZE).is_empty());
}
