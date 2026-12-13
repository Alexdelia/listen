use std::iter;

use super::limit::{Limit, Slot, cap_of, running_of, shared};

#[test]
fn every_slot_under_the_cap_is_taken_at_once() {
	let limit = Limit::with(6);
	let slot_list: Vec<Slot<'_>> = iter::repeat_with(|| limit.acquire()).take(6).collect();

	assert_eq!(running_of(&limit), 6);

	drop(slot_list);
}

#[test]
fn a_released_slot_is_taken_again() {
	let limit = Limit::with(1);
	let slot = limit.acquire();

	assert_eq!(running_of(&limit), 1);

	drop(slot);

	assert_eq!(running_of(&limit), 0);
	assert_eq!(running_of(shared()), 0);
}

#[test]
fn two_slow_answers_in_a_row_lower_the_cap() {
	let limit = Limit::with(6);

	limit.throttled();

	assert_eq!(cap_of(&limit), 6);

	limit.throttled();

	assert_eq!(cap_of(&limit), 3);
}

#[test]
fn a_handed_back_transfer_forgets_the_slow_streak() {
	let limit = Limit::with(6);

	limit.throttled();
	limit.settled();
	limit.throttled();

	assert_eq!(cap_of(&limit), 6);
}

#[test]
fn the_cap_never_falls_below_one_request() {
	let limit = Limit::with(1);

	limit.throttled();
	limit.throttled();

	assert_eq!(cap_of(&limit), 1);
}

#[test]
fn the_shared_limit_starts_at_six() {
	assert_eq!(cap_of(shared()), 6);
}
