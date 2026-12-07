use std::{
	fs::File,
	io::{self, Write as _},
};

use console::Term;

use super::pty_as_stdin::pty_as_stdin;

pub fn typing(keystroke: &str) -> io::Result<(File, Term)> {
	console::set_colors_enabled(false);
	console::set_colors_enabled_stderr(false);

	pty_as_stdin().and_then(typed(keystroke))
}

fn typed(keystroke: &str) -> impl FnOnce((File, Term)) -> io::Result<(File, Term)> + '_ {
	move |(mut keyboard, term)| {
		keyboard
			.write_all(keystroke.as_bytes())
			.map(|()| (keyboard, term))
	}
}
