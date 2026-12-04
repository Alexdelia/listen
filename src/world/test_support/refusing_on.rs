use std::io::{self, Write};

pub(crate) struct RefusingOn(pub &'static str);

impl Write for RefusingOn {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		if String::from_utf8_lossy(buf).contains(self.0) {
			return Err(io::Error::other("refused"));
		}

		Ok(buf.len())
	}
}
