use crate::recommend::island::{found::Found, test_support::found};

fn name(found: &Found) -> Vec<&str> {
	found
		.island
		.iter()
		.map(|island| island.name.as_str())
		.collect()
}

#[test]
fn an_island_with_no_candidate_is_barren() {
	assert_eq!(found(&[3, 0, 2, 0]).barren(), vec![1, 3]);
}

#[test]
fn an_island_serving_everything_leaves_nothing_barren() {
	assert_eq!(found(&[1, 2, 3]).barren(), Vec::<usize>::new());
}

#[test]
fn a_barren_island_hands_back_the_seeds_it_held() {
	let list = found(&[3, 0, 2]);

	assert_eq!(list.seed(&list.barren()), vec![1, 1]);
}

#[test]
fn an_island_with_no_candidate_is_dropped_from_the_list() {
	assert_eq!(name(&found(&[3, 0, 2, 0]).live()), vec!["isl0", "isl2"]);
}

#[test]
fn the_cohort_and_the_candidates_travel_with_the_island_they_belong_to() {
	let live = found(&[3, 0, 2, 0]).live();

	assert_eq!(
		live.cohort.iter().map(Vec::len).collect::<Vec<_>>(),
		vec![4, 3]
	);
	assert_eq!(
		live.candidate.iter().map(Vec::len).collect::<Vec<_>>(),
		vec![3, 2]
	);
}

#[test]
fn a_list_where_every_island_serves_something_is_left_alone() {
	assert_eq!(
		name(&found(&[1, 2, 3]).live()),
		vec!["isl0", "isl1", "isl2"]
	);
}

#[test]
fn a_list_where_no_island_serves_anything_comes_back_empty() {
	let live = found(&[0, 0]).live();

	assert!(live.island.is_empty());
	assert!(live.cohort.is_empty());
	assert!(live.candidate.is_empty());
}
