use std::fmt;
use std::io;
use std::process::{ExitStatus, Output};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use crate::call::Call;
use crate::run::Run;
use crate::running::Running;

pub struct Gate {
	changed: Condvar,
	inner: Arc<dyn Run>,
	state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
	entered: bool,
	open: bool,
}

impl Gate {
	pub fn entered(&self) {
		self.wait_until(|state| state.entered);
	}

	fn lock(&self) -> MutexGuard<'_, State> {
		self.state.lock().unwrap_or_else(PoisonError::into_inner)
	}

	#[must_use = "only an output asked through the returned gate waits for it to open"]
	pub fn new(inner: Arc<dyn Run>) -> Self {
		Self {
			changed: Condvar::new(),
			inner,
			state: Mutex::new(State::default()),
		}
	}

	pub fn open(&self) {
		self.lock().open = true;
		self.changed.notify_all();
	}

	fn wait_until(&self, reached: fn(&State) -> bool) {
		drop(
			self.changed
				.wait_while(self.lock(), |state| !reached(state))
				.unwrap_or_else(PoisonError::into_inner),
		);
	}
}

impl Run for Gate {
	fn output(&self, call: &Call) -> io::Result<Output> {
		self.lock().entered = true;
		self.changed.notify_all();
		self.wait_until(|state| state.open);
		self.inner.output(call)
	}

	fn spawn(&self, call: &Call) -> io::Result<Box<dyn Running>> {
		self.inner.spawn(call)
	}

	fn status(&self, call: &Call) -> io::Result<ExitStatus> {
		self.inner.status(call)
	}
}

impl fmt::Debug for Gate {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Gate")
			.field("state", &self.state)
			.finish_non_exhaustive()
	}
}
