use std::{fs::File, io::Write as _};

use console::Term;

use super::pty_as_stdin::pty_as_stdin;

pub(crate) fn keyboard_typing(keystroke: &str) -> (File, Term) {
	let (mut keyboard, term) = pty_as_stdin().expect("pty becomes stdin");
	keyboard
		.write_all(keystroke.as_bytes())
		.expect("keystroke is written");

	(keyboard, term)
}
