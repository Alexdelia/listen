use std::io;
use std::process::{ExitStatus, Output};

use crate::call::Call;
use crate::running::Running;

pub trait Run: Send + Sync {
	fn output(&self, call: &Call) -> io::Result<Output>;
	fn spawn(&self, call: &Call) -> io::Result<Box<dyn Running>>;
	fn status(&self, call: &Call) -> io::Result<ExitStatus>;
}
