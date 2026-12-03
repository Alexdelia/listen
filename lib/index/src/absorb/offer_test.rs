use crate::{
	absorb::{
		offer::{left, resuming},
		test_support::{FOLDED, NEXT, Refusing, WAITING, reaching, said, waiting},
	},
	dump,
};

#[test]
fn what_a_previous_run_already_folded_is_never_offered_again() {
	let chain = vec![
		waiting(2594, 20_260_713_000_003, FOLDED),
		waiting(2595, 20_260_714_000_003, WAITING),
	];

	let left = left(&chain, &reaching(NEXT, None)).unwrap();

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
	.unwrap();

	assert_eq!(dump::weight(&left), WAITING);
}

#[test]
fn a_timestamp_nobody_can_read_leaves_nothing_to_offer() {
	let chain = vec![waiting(2594, 20_260_713_000_003, FOLDED)];

	let failure = left(&chain, &reaching("sometime", None)).err().unwrap();

	assert_eq!(failure.to_string(), "cannot read the timestamp sometime");
}

#[test]
fn a_run_that_starts_from_nothing_resumes_nothing_and_says_nothing() {
	let chain = vec![waiting(2594, 20_260_713_000_003, FOLDED)];
	let left = left(&chain, &reaching("2026-07-01 00:00:03.000000+00:00", None)).unwrap();
	let mut out = Vec::new();

	resuming(&chain, &left, &mut out).unwrap();

	assert_eq!(said(&out), "");
}

#[test]
fn a_run_that_resumes_says_how_many_dumps_a_previous_run_absorbed() {
	let chain = vec![
		waiting(2594, 20_260_713_000_003, FOLDED),
		waiting(2595, 20_260_714_000_003, WAITING),
	];
	let left = left(&chain, &reaching(NEXT, None)).unwrap();
	let mut out = Vec::new();

	resuming(&chain, &left, &mut out).unwrap();

	assert_eq!(
		said(&out),
		"1 of them already absorbed by a previous run, 1 left\n"
	);
}

#[test]
fn a_resumption_that_cannot_be_said_fails() {
	let chain = vec![
		waiting(2594, 20_260_713_000_003, FOLDED),
		waiting(2595, 20_260_714_000_003, WAITING),
	];
	let left = left(&chain, &reaching(NEXT, None)).unwrap();

	let failure = resuming(&chain, &left, &mut Refusing::to_say("already absorbed")).unwrap_err();

	assert_eq!(failure.to_string(), "refused to say already absorbed");
}
