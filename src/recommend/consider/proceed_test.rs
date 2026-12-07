use std::ops::ControlFlow;

use listen_prompt::test_support::typing::typing;

use crate::{recommend::consider::proceed::proceed, world::test_support::Refusing};

#[test]
fn a_yes_goes_on_to_the_next_recommendation() {
	let (_keyboard, term) = typing("y").expect("the keystroke is typed");
	let mut out = Vec::new();

	assert_eq!(
		proceed(&mut out, &term).expect("a readable terminal"),
		ControlFlow::Continue(())
	);
}

#[test]
fn a_no_stops_the_run() {
	let (_keyboard, term) = typing("n").expect("the keystroke is typed");
	let mut out = Vec::new();

	assert_eq!(
		proceed(&mut out, &term).expect("a readable terminal"),
		ControlFlow::Break(())
	);
}

#[test]
fn enter_goes_on_since_continuing_is_the_default() {
	let (_keyboard, term) = typing("\n").expect("the keystroke is typed");
	let mut out = Vec::new();

	assert_eq!(
		proceed(&mut out, &term).expect("a readable terminal"),
		ControlFlow::Continue(())
	);
}

#[test]
fn a_blank_line_is_left_before_the_question() {
	let (_keyboard, term) = typing("y").expect("the keystroke is typed");
	let mut out = Vec::new();

	let flow = proceed(&mut out, &term).expect("a readable terminal");

	assert_eq!(flow, ControlFlow::Continue(()));
	assert_eq!(out, b"\n");
}

#[test]
fn a_terminal_that_cannot_be_read_fails_the_run() {
	let (keyboard, term) = typing("y").expect("the keystroke is typed");
	drop(keyboard);
	let mut out = Vec::new();

	let error = proceed(&mut out, &term).expect_err("a closed pty is refused");

	assert_eq!(error.to_string(), "cannot read stdin");
}

#[test]
fn a_writer_that_refuses_fails_the_run() {
	let (_keyboard, term) = typing("y").expect("the keystroke is typed");

	assert_eq!(
		proceed(&mut Refusing, &term).unwrap_err().to_string(),
		"refused"
	);
}
