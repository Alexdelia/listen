use std::io::{self, Write};

#[derive(Clone, Copy, Debug)]
pub struct Complaint;

impl Write for Complaint {
	fn flush(&mut self) -> io::Result<()> {
		io::stderr().flush()
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		io::stderr().write(buf)
	}
}
