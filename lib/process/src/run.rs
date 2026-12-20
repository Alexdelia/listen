use std::io;
use std::process::{ExitStatus, Output};

use crate::call::Call;
use crate::halt::Halt;
use crate::running::Running;

pub trait Run: Send + Sync {
	fn output(&self, call: &Call) -> io::Result<Output>;

	fn output_under(&self, call: &Call, halt: &Halt) -> io::Result<Output> {
		halt.refuse()?;
		self.output(call)
	}

	fn spawn(&self, call: &Call) -> io::Result<Box<dyn Running>>;

	fn spawn_under(&self, call: &Call, halt: &Halt) -> io::Result<Box<dyn Running>> {
		halt.refuse()?;
		self.spawn(call)
	}

	fn status(&self, call: &Call) -> io::Result<ExitStatus>;
}
