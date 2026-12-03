use std::io::{self, Cursor, Read, Write};
use std::process::ExitStatus;

use crate::running::Running;
use crate::test_support::feed::Feed;

#[derive(Debug)]
pub(super) struct Canned {
	status: ExitStatus,
	stderr: Option<Cursor<Vec<u8>>>,
	stdin: Option<Feed>,
	stdout: Option<Cursor<Vec<u8>>>,
}

impl Canned {
	pub(super) const fn new(
		status: ExitStatus,
		stderr: Option<Cursor<Vec<u8>>>,
		stdin: Option<Feed>,
		stdout: Option<Cursor<Vec<u8>>>,
	) -> Self {
		Self {
			status,
			stderr,
			stdin,
			stdout,
		}
	}
}

impl Running for Canned {
	fn stderr(&mut self) -> Option<Box<dyn Read + Send>> {
		self.stderr
			.take()
			.map(|pipe| -> Box<dyn Read + Send> { Box::new(pipe) })
	}

	fn stdin(&mut self) -> Option<Box<dyn Write + Send>> {
		self.stdin
			.take()
			.map(|pipe| -> Box<dyn Write + Send> { Box::new(pipe) })
	}

	fn stdout(&mut self) -> Option<Box<dyn Read + Send>> {
		self.stdout
			.take()
			.map(|pipe| -> Box<dyn Read + Send> { Box::new(pipe) })
	}

	fn wait(&mut self) -> io::Result<ExitStatus> {
		Ok(self.status)
	}
}
