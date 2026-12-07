use crate::{confirm::confirm, test_support::typing::typing};

fn answer(keystroke: &str, default: bool) -> bool {
	let (_keyboard, term) = typing(keystroke).expect("the keystroke is typed");

	confirm(&term, "go", default).expect("confirm reads from the pty")
}

#[test]
fn confirm_answers_yes_from_the_keyboard() {
	assert!(answer("y", false));
}

#[test]
fn confirm_takes_the_default_on_enter() {
	assert!(answer("\n", true));
}

#[test]
fn confirm_fails_when_the_terminal_cannot_be_used() {
	let (keyboard, term) = typing("y").expect("the keystroke is typed");
	drop(keyboard);

	let error = confirm(&term, "go", false).expect_err("a closed pty is refused");

	assert!(format!("{error:?}").contains("cannot read stdin"));
}
