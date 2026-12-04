use std::time::Duration;

use crate::meta_brainz::wait::{
	LONGEST_WAIT, MARGIN, RETRY, Taken, UNSAID_WAIT, held, sit_through, too_long, unsaid,
};

#[test]
fn no_wait_holds_a_host_for_longer_than_this_run_would_sit_through_itself() {
	assert_eq!(held(Duration::from_secs(30)), Duration::from_secs(30));
	assert_eq!(held(sit_through(LONGEST_WAIT)), sit_through(LONGEST_WAIT));
	assert_eq!(held(Duration::from_secs(3600)), sit_through(LONGEST_WAIT));
}

#[test]
fn a_wait_a_service_names_is_sat_through_a_moment_past_what_it_asked_for() {
	assert_eq!(
		sit_through(Duration::from_secs(30)),
		Duration::from_secs(31)
	);
}

#[test]
fn the_longest_wait_a_run_accepts_is_judged_on_what_was_asked_not_on_the_margin() {
	assert!(!too_long(LONGEST_WAIT));
	assert_eq!(sit_through(LONGEST_WAIT), LONGEST_WAIT + MARGIN);
}

#[test]
fn each_wait_taken_moves_the_ladder_one_rung_along() {
	let mut taken = Taken::none();

	assert_eq!(taken.wait(None), unsaid(0));

	taken.took();

	assert_eq!(taken.wait(None), unsaid(1));

	taken.took();

	assert_eq!(taken.wait(None), unsaid(2));
}

#[test]
fn a_service_naming_the_same_short_wait_over_and_over_is_still_backed_off_from() {
	let mut taken = Taken::none();
	let named = Some(Duration::from_secs(1));

	assert_eq!(taken.wait(named), sit_through(Duration::from_secs(1)));

	taken.took();

	assert_eq!(taken.wait(named), unsaid(1));

	taken.took();

	assert_eq!(taken.wait(named), unsaid(2));
}

#[test]
fn every_retry_counts_against_the_budget() {
	let mut taken = Taken::none();

	for _ in 0..RETRY {
		assert!(taken.left());
		taken.took();
	}

	assert!(!taken.left());
}

#[test]
fn a_wait_a_service_names_is_taken_whole_while_it_stands_over_the_ladder() {
	let mut taken = Taken::none();

	taken.took();

	assert_eq!(
		taken.wait(Some(Duration::from_secs(30))),
		sit_through(Duration::from_secs(30))
	);
}

#[test]
fn the_first_wait_a_service_names_none_for_is_the_unsaid_one() {
	assert_eq!(unsaid(0), UNSAID_WAIT);
}

#[test]
fn each_unsaid_wait_doubles_the_one_taken_before_it() {
	assert_eq!(unsaid(1), UNSAID_WAIT * 2);
	assert_eq!(unsaid(2), UNSAID_WAIT * 4);
	assert_eq!(unsaid(3), UNSAID_WAIT * 8);
}

#[test]
fn every_unsaid_wait_a_run_can_reach_stays_within_what_it_sits_through() {
	for taken in 0..=RETRY {
		assert!(!too_long(unsaid(taken)), "unsaid({taken}) is given up on");
	}
}

#[test]
fn a_wait_past_the_longest_one_is_given_up_on_rather_than_knocked_on_early() {
	assert!(too_long(Duration::from_secs(90)));
	assert!(too_long(LONGEST_WAIT + Duration::from_secs(1)));
}

#[test]
fn a_wait_the_run_can_sit_through_is_waited_out() {
	assert!(!too_long(LONGEST_WAIT));
	assert!(!too_long(Duration::from_secs(30)));
	assert!(!too_long(UNSAID_WAIT));
}
