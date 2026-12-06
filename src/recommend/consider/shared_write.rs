use std::{
	io::{self, Write},
	sync::{Mutex, MutexGuard, PoisonError},
};

pub(super) struct SharedWrite<'shared>(Mutex<&'shared mut (dyn Write + Send)>);

impl<'shared> SharedWrite<'shared> {
	fn lock(&self) -> MutexGuard<'_, &'shared mut (dyn Write + Send)> {
		self.0.lock().unwrap_or_else(PoisonError::into_inner)
	}

	pub(super) fn new(out: &'shared mut (dyn Write + Send)) -> Self {
		Self(Mutex::new(out))
	}
}

impl Write for &SharedWrite<'_> {
	fn flush(&mut self) -> io::Result<()> {
		self.lock().flush()
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		self.lock().write(buf)
	}
}
