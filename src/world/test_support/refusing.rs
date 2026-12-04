use std::io::{self, Write};

#[derive(Clone, Copy)]
pub(crate) struct Refusing;

impl Write for Refusing {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
		Err(io::Error::other("refused"))
	}
}
