use std::{
	fmt,
	io::{self, Write},
	sync::{Mutex, MutexGuard, PoisonError},
};

pub(super) type Writer<'writer> = Mutex<&'writer mut (dyn Write + Send)>;

pub(super) struct Shared<'lock, 'writer> {
	writer: &'lock Writer<'writer>,
}

impl<'lock, 'writer> Shared<'lock, 'writer> {
	fn locked(&self) -> MutexGuard<'lock, &'writer mut (dyn Write + Send)> {
		self.writer.lock().unwrap_or_else(PoisonError::into_inner)
	}

	pub(super) const fn new(writer: &'lock Writer<'writer>) -> Self {
		Self { writer }
	}
}

impl Write for Shared<'_, '_> {
	fn flush(&mut self) -> io::Result<()> {
		self.locked().flush()
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		self.locked().write(buf)
	}

	fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
		self.locked().write_all(buf)
	}

	fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> io::Result<()> {
		self.locked().write_fmt(args)
	}
}
