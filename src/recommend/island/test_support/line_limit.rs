use std::io::{self, Write};

const ROOM_LIMIT: usize = 1000;

pub(in crate::recommend::island) struct LineLimit {
	limit: usize,
	written: usize,
}

impl LineLimit {
	pub(in crate::recommend::island) const fn after(limit: usize) -> Self {
		Self { limit, written: 0 }
	}

	pub(in crate::recommend::island) fn needed(
		run: impl Fn(&mut dyn Write) -> miette::Result<()>,
	) -> usize {
		(0..ROOM_LIMIT)
			.find(|limit| run(&mut Self::after(*limit)).is_ok())
			.expect("the writer is roomy enough at some limit")
	}
}

impl Write for LineLimit {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		if self.written >= self.limit {
			return Err(io::Error::other("the line limit is reached"));
		}

		if buf.contains(&b'\n') {
			self.written = self.written.saturating_add(1);
		}

		Ok(buf.len())
	}
}
