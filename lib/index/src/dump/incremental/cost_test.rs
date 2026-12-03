use crate::test_support::scratch;

use super::{
	cost::{room, weight},
	test_support::{MEBI, TWO_MEBI, pending},
};

#[test]
fn what_the_chain_weighs_is_the_sum_of_its_archives() {
	let pending_list = [
		pending("2634-20260820-000003", MEBI),
		pending("2635-20260821-000003", TWO_MEBI),
	];

	assert_eq!(
		weight(&pending_list.iter().collect::<Vec<_>>()),
		MEBI + TWO_MEBI
	);
}

#[test]
fn a_chain_whose_biggest_archive_fits_at_once_has_room() {
	let dir = scratch::of("cost", "fits");
	let pending_list = [pending("2634-20260820-000003", MEBI)];

	room(&dir, &pending_list.iter().collect::<Vec<_>>(), 4).unwrap();
}

#[test]
fn a_chain_whose_biggest_archive_cannot_be_held_at_once_is_refused() {
	let dir = scratch::of("cost", "refused");
	let pending_list = [
		pending("2634-20260820-000003", MEBI),
		pending("2635-20260821-000003", u64::MAX),
	];

	let error = room(&dir, &pending_list.iter().collect::<Vec<_>>(), 4).unwrap_err();

	assert!(error.to_string().starts_with("the dump needs "), "{error}");
}

#[test]
fn an_empty_chain_needs_no_room() {
	let dir = scratch::of("cost", "empty");

	room(&dir, &[], 4).unwrap();
}
