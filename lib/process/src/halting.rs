use std::fmt;
use std::io;
use std::process::{ExitStatus, Output};
use std::sync::Arc;

use crate::call::Call;
use crate::halt::Halt;
use crate::run::Run;
use crate::running::Running;

pub struct Halting {
	halt: Halt,
	inner: Arc<dyn Run>,
}

impl Halting {
	#[must_use = "only calls run through the returned runner obey the halt"]
	pub fn new(inner: Arc<dyn Run>, halt: Halt) -> Self {
		Self { halt, inner }
	}
}

impl Run for Halting {
	fn output(&self, call: &Call) -> io::Result<Output> {
		self.inner.output_under(call, &self.halt)
	}

	fn spawn(&self, call: &Call) -> io::Result<Box<dyn Running>> {
		self.inner.spawn_under(call, &self.halt)
	}

	fn status(&self, call: &Call) -> io::Result<ExitStatus> {
		self.halt.refuse()?;
		self.inner.status(call)
	}
}

impl fmt::Debug for Halting {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Halting")
			.field("halt", &self.halt)
			.finish_non_exhaustive()
	}
}
