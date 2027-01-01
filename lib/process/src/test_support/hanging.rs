use std::io;
use std::process::{ExitStatus, Output};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use crate::call::Call;
use crate::halt::{Halt, halted};
use crate::run::Run;
use crate::running::Running;

#[derive(Debug, Default)]
pub struct Hanging {
	call_list: Mutex<Vec<Call>>,
	recorded: Condvar,
}

impl Hanging {
	#[must_use = "recorded calls prove nothing until they are asserted on"]
	pub fn calls(&self) -> Vec<Call> {
		self.lock().clone()
	}

	pub fn entered(&self) {
		drop(
			self.recorded
				.wait_while(self.lock(), |call_list| call_list.is_empty())
				.unwrap_or_else(PoisonError::into_inner),
		);
	}

	fn hang(&self, call: &Call, halt: &Halt) -> io::Error {
		self.lock().push(call.clone());
		self.recorded.notify_all();
		halt.wait();
		halted()
	}

	fn lock(&self) -> MutexGuard<'_, Vec<Call>> {
		self.call_list
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
	}
}

impl Run for Hanging {
	fn output(&self, _call: &Call) -> io::Result<Output> {
		Err(outside())
	}

	fn output_under(&self, call: &Call, halt: &Halt) -> io::Result<Output> {
		Err(self.hang(call, halt))
	}

	fn spawn(&self, _call: &Call) -> io::Result<Box<dyn Running>> {
		Err(outside())
	}

	fn spawn_under(&self, call: &Call, halt: &Halt) -> io::Result<Box<dyn Running>> {
		Err(self.hang(call, halt))
	}

	fn status(&self, _call: &Call) -> io::Result<ExitStatus> {
		Err(outside())
	}
}

fn outside() -> io::Error {
	io::Error::other("hanging answers only under a halt")
}
