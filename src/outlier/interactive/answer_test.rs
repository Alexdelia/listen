use listen_prompt::test_support::typing::typing;

use crate::{
	declaration::Source,
	outlier::{
		interactive::answer::{Answer, ask},
		test_support::record,
	},
	world::test_support::mute,
};

fn answered(keystroke: &str) -> Answer {
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");

	ask(&term, &record(Source::from_u128(1))).unwrap()
}

#[test]
fn y_applies_the_observed_q() {
	assert!(matches!(answered("y"), Answer::Apply(2)));
}

#[test]
fn a_capital_y_applies_the_observed_q_too() {
	assert!(matches!(answered("Y"), Answer::Apply(2)));
}

#[test]
fn enter_applies_the_observed_q() {
	assert!(matches!(answered("\n"), Answer::Apply(2)));
}

#[test]
fn n_skips() {
	assert!(matches!(answered("n"), Answer::Skip));
}

#[test]
fn p_plays() {
	assert!(matches!(answered("p"), Answer::Play));
}

#[test]
fn q_quits() {
	assert!(matches!(answered("q"), Answer::Quit));
}

#[test]
fn a_digit_applies_that_q() {
	for (keystroke, level) in [("0", 0), ("1", 1), ("2", 2), ("3", 3), ("4", 4)] {
		assert!(
			matches!(answered(keystroke), Answer::Apply(applied) if applied == level),
			"{keystroke}"
		);
	}
}

#[test]
fn a_key_no_choice_holds_is_asked_again() {
	assert!(matches!(answered("x5n"), Answer::Skip));
}

#[test]
fn no_terminal_is_no_answer() {
	let error = ask(&mute(), &record(Source::from_u128(1))).err().unwrap();

	assert_eq!(error.to_string(), "no terminal to read apply from");
}
