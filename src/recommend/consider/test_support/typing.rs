use std::{fs::File, io::Write as _};

use console::Term;
use listen_prompt::test_support::pty_as_stdin::pty_as_stdin;

pub(in crate::recommend::consider) fn typing(keystroke: &str) -> (File, Term) {
	console::set_colors_enabled(false);
	console::set_colors_enabled_stderr(false);

	let (mut keyboard, term) = pty_as_stdin().expect("a pty becomes stdin");
	keyboard
		.write_all(keystroke.as_bytes())
		.expect("the keystroke is typed");

	(keyboard, term)
}
