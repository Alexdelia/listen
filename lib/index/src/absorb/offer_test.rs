use crate::{
	absorb::{
		offer::left,
		test_support::{FOLDED, NEXT, WAITING, reaching, waiting},
	},
	dump,
};

#[test]
fn what_a_previous_run_already_folded_is_never_offered_again() {
	let chain = vec![
		waiting(2594, 20_260_713_000_003, FOLDED),
		waiting(2595, 20_260_714_000_003, WAITING),
	];

	let left = left(&chain, &reaching(NEXT, None)).unwrap_or_default();

	assert_eq!(left.len(), 1);
	assert_eq!(
		dump::weight(&left),
		WAITING,
		"what is asked for is what is still to fetch"
	);
}

#[test]
fn the_number_a_previous_run_read_through_decides_what_is_left_over_the_second_a_name_carries() {
	let chain = vec![
		waiting(2672, 20_260_922_000_003, FOLDED),
		waiting(2673, 20_260_922_000_002, WAITING),
	];

	let left = left(
		&chain,
		&reaching("2026-09-22 00:00:03.049829+00:00", Some(2672)),
	)
	.unwrap_or_default();

	assert_eq!(dump::weight(&left), WAITING);
}
