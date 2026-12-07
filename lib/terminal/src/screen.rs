use std::io::{self, Write};

#[derive(Clone, Copy, Debug)]
pub struct Screen;

impl Write for Screen {
	fn flush(&mut self) -> io::Result<()> {
		io::stdout().flush()
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		io::stdout().write(buf)
	}
}
