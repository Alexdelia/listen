use std::io;

use indicatif::TermLike;

const WIDTH: u16 = 80;

#[derive(Debug)]
pub(in crate::tag_suggestion) struct Blank;

impl TermLike for Blank {
	fn clear_line(&self) -> io::Result<()> {
		Ok(())
	}

	fn flush(&self) -> io::Result<()> {
		Ok(())
	}

	fn move_cursor_down(&self, _n: usize) -> io::Result<()> {
		Ok(())
	}

	fn move_cursor_left(&self, _n: usize) -> io::Result<()> {
		Ok(())
	}

	fn move_cursor_right(&self, _n: usize) -> io::Result<()> {
		Ok(())
	}

	fn move_cursor_up(&self, _n: usize) -> io::Result<()> {
		Ok(())
	}

	fn width(&self) -> u16 {
		WIDTH
	}

	fn write_line(&self, _s: &str) -> io::Result<()> {
		Ok(())
	}

	fn write_str(&self, _s: &str) -> io::Result<()> {
		Ok(())
	}
}
