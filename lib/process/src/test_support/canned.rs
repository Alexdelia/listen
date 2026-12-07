use std::io::{self, Cursor, Read, Write};
use std::process::ExitStatus;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::running::Running;
use crate::test_support::feed::Feed;

#[derive(Debug)]
pub(super) struct Canned {
	killed: Arc<AtomicUsize>,
	status: ExitStatus,
	stderr: Option<Cursor<Vec<u8>>>,
	stdin: Option<Feed>,
	stdout: Option<Cursor<Vec<u8>>>,
}

impl Canned {
	pub(super) const fn new(
		killed: Arc<AtomicUsize>,
		status: ExitStatus,
		stderr: Option<Cursor<Vec<u8>>>,
		stdin: Option<Feed>,
		stdout: Option<Cursor<Vec<u8>>>,
	) -> Self {
		Self {
			killed,
			status,
			stderr,
			stdin,
			stdout,
		}
	}
}

impl Running for Canned {
	fn kill(&mut self) -> io::Result<()> {
		let _earlier_kills = self.killed.fetch_add(1, Ordering::SeqCst);
		Ok(())
	}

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
