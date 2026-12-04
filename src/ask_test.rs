use std::io::Write as _;

use console::Term;
use listen_index::Decide as _;
use listen_prompt::test_support::pty_as_stdin::pty_as_stdin;

use crate::ask::Terminal;

fn asked(keystroke: &str, default: bool) -> bool {
	console::set_colors_enabled(false);
	let (mut keyboard, term): (_, Term) = pty_as_stdin().unwrap();
	keyboard.write_all(keystroke.as_bytes()).unwrap();

	Terminal(term).confirm("go", default).unwrap()
}

#[test]
fn yes_comes_from_the_terminal_it_holds() {
	assert!(asked("y", false));
}

#[test]
fn no_comes_from_the_terminal_it_holds() {
	assert!(!asked("n", true));
}

#[test]
fn enter_takes_the_default() {
	assert!(asked("\n", true));
}
