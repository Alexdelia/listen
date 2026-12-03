use std::io::{self, Write};

pub(crate) struct Refusing {
	accepted: Vec<u8>,
	word: String,
}

impl Refusing {
	pub(crate) fn accepted(&self) -> &[u8] {
		&self.accepted
	}

	pub(crate) fn to_say(word: impl Into<String>) -> Self {
		Self {
			accepted: Vec::new(),
			word: word.into(),
		}
	}
}

impl Write for Refusing {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		if String::from_utf8_lossy(buf).contains(&self.word) {
			return Err(io::Error::other(format!("refused to say {}", self.word)));
		}

		self.accepted.extend_from_slice(buf);

		Ok(buf.len())
	}
}
