use std::{
	io,
	sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use indicatif::TermLike;

const WIDTH: u16 = 80;

#[derive(Clone, Debug, Default)]
pub(crate) struct RecordingTerm {
	written: Arc<Mutex<Vec<String>>>,
}

impl RecordingTerm {
	pub(crate) fn last(&self) -> Option<String> {
		self.lock().last().cloned()
	}

	fn lock(&self) -> MutexGuard<'_, Vec<String>> {
		self.written.lock().unwrap_or_else(PoisonError::into_inner)
	}

	fn record(&self, text: &str) {
		let shown = text.trim();

		if !shown.is_empty() {
			self.lock().push(shown.to_owned());
		}
	}
}

impl TermLike for RecordingTerm {
	fn clear_line(&self) -> io::Result<()> {
		Ok(())
	}

	fn flush(&self) -> io::Result<()> {
		Ok(())
	}

	fn move_cursor_down(&self, _: usize) -> io::Result<()> {
		Ok(())
	}

	fn move_cursor_left(&self, _: usize) -> io::Result<()> {
		Ok(())
	}

	fn move_cursor_right(&self, _: usize) -> io::Result<()> {
		Ok(())
	}

	fn move_cursor_up(&self, _: usize) -> io::Result<()> {
		Ok(())
	}

	fn width(&self) -> u16 {
		WIDTH
	}

	fn write_line(&self, s: &str) -> io::Result<()> {
		self.record(s);

		Ok(())
	}

	fn write_str(&self, s: &str) -> io::Result<()> {
		self.record(s);

		Ok(())
	}
}
