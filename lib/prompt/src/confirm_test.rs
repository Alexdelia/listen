use std::io::Write as _;

use crate::{confirm::confirm, test_support::pty_as_stdin::pty_as_stdin};

fn answer(keystroke: &str, default: bool) -> bool {
	let (mut keyboard, term) = pty_as_stdin();
	keyboard
		.write_all(keystroke.as_bytes())
		.expect("keystroke is written");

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
