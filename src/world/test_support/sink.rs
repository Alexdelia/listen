use std::{
	io::{self, Write},
	sync::{Arc, Mutex, MutexGuard, PoisonError},
};

#[derive(Clone, Default)]
pub(crate) struct Sink(Arc<Mutex<Vec<u8>>>);

impl Sink {
	fn lock(&self) -> MutexGuard<'_, Vec<u8>> {
		self.0.lock().unwrap_or_else(PoisonError::into_inner)
	}

	pub(crate) fn text(&self) -> String {
		String::from_utf8(self.lock().clone()).unwrap()
	}
}

impl Write for Sink {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		self.lock().extend_from_slice(buf);

		Ok(buf.len())
	}
}
