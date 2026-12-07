use crate::{
	terminal::interactive,
	test_support::{no_terminal::no_terminal, pty_as_stdin::pty_as_stdin},
};

#[test]
fn interactive_is_true_on_a_pty_and_false_on_dev_null() {
	let (_keyboard, pty) = pty_as_stdin().expect("pty becomes stdin");

	assert!(interactive(&pty));
	assert!(!interactive(&no_terminal()));
}
