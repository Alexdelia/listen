use std::time::{Duration, SystemTime};

use listen_clock::{Clock as _, test_support::Manual};

use crate::music_brainz::auth::{
	held::{Held, MARGIN, access, fresh, keep},
	token::Token,
};

fn clock() -> Manual {
	Manual::at(SystemTime::UNIX_EPOCH)
}

fn held_for(lasts: Duration, clock: &Manual) -> Held {
	Held {
		access: String::from("access"),
		until: clock.now().checked_add(lasts).expect("an instant in range"),
	}
}

fn token(lasts: Option<Duration>) -> Token {
	Token {
		access: String::from("access"),
		lasts,
		refresh: None,
	}
}

#[test]
fn a_token_with_time_left_is_reused() {
	let clock = clock();

	assert!(fresh(
		&held_for(Duration::from_secs(3600), &clock),
		clock.now()
	));
}

#[test]
fn a_token_about_to_expire_is_not_reused() {
	let clock = clock();

	assert!(!fresh(&held_for(MARGIN, &clock), clock.now()));
}

#[test]
fn nothing_is_held_before_a_token_is_kept() {
	assert_eq!(access(&clock()), None);
}

#[test]
fn a_kept_token_is_handed_back_while_it_has_time_left() {
	let clock = clock();

	keep(&clock, &token(Some(Duration::from_secs(3600))));

	assert_eq!(access(&clock), Some(String::from("access")));
}

#[test]
fn a_kept_token_is_let_go_once_the_clock_runs_it_down() {
	let clock = clock();

	keep(&clock, &token(Some(Duration::from_secs(3600))));
	clock.sleep(Duration::from_secs(3600));

	assert_eq!(access(&clock), None);
}

#[test]
fn a_token_with_no_lifetime_is_not_kept() {
	let clock = clock();

	keep(&clock, &token(None));

	assert_eq!(access(&clock), None);
}

#[test]
fn a_token_lasting_past_what_a_clock_can_count_is_not_kept() {
	let clock = clock();

	keep(&clock, &token(Some(Duration::MAX)));

	assert_eq!(access(&clock), None);
}
