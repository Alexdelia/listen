use std::{
	io::{self, Read, Write},
	process::{ExitStatus, Output},
};

use listen_process::{Call, Run, Running};

pub(crate) struct Lost;

struct Gone;

impl Run for Lost {
	fn output(&self, _: &Call) -> io::Result<Output> {
		Err(io::Error::other("lost"))
	}

	fn spawn(&self, _: &Call) -> io::Result<Box<dyn Running>> {
		Ok(Box::new(Gone))
	}

	fn status(&self, _: &Call) -> io::Result<ExitStatus> {
		Err(io::Error::other("lost"))
	}
}

impl Running for Gone {
	fn kill(&mut self) -> io::Result<()> {
		Err(io::Error::other("lost"))
	}

	fn stderr(&mut self) -> Option<Box<dyn Read + Send>> {
		None
	}

	fn stdin(&mut self) -> Option<Box<dyn Write + Send>> {
		None
	}

	fn stdout(&mut self) -> Option<Box<dyn Read + Send>> {
		None
	}

	fn wait(&mut self) -> io::Result<ExitStatus> {
		Err(io::Error::other("lost"))
	}
}
