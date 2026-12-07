use std::io::{self, Write};
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Debug)]
pub(super) struct Feed {
	sink: Arc<Mutex<Vec<u8>>>,
}

impl Feed {
	pub(super) const fn new(sink: Arc<Mutex<Vec<u8>>>) -> Self {
		Self { sink }
	}
}

impl Write for Feed {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		self.sink
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
			.extend_from_slice(buf);
		Ok(buf.len())
	}
}
