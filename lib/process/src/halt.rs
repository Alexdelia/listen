use std::io::{self, ErrorKind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use rustix::process::{Pid, Signal, kill_process_group};

#[derive(Clone, Debug, Default)]
pub struct Halt {
	shared: Arc<Shared>,
}

#[derive(Debug, Default)]
struct Shared {
	changed: Condvar,
	state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
	group_list: Vec<u32>,
	halted: bool,
}

#[derive(Debug)]
pub(crate) struct Entered {
	group: u32,
	halt: Halt,
}

impl Halt {
	pub(crate) fn enter(&self, group: u32) -> io::Result<Entered> {
		let mut state = self.lock();
		if state.halted {
			drop(state);
			let _gone_already: io::Result<()> = kill(group);
			return Err(halted());
		}
		state.group_list.push(group);
		drop(state);
		Ok(Entered {
			group,
			halt: self.clone(),
		})
	}

	#[cfg(test)]
	pub(crate) fn entered_count(&self) -> usize {
		self.lock().group_list.len()
	}

	pub fn halt(&self) {
		let mut state = self.lock();
		state.halted = true;
		for group in &state.group_list {
			let _gone_already: io::Result<()> = kill(*group);
		}
		drop(state);
		self.shared.changed.notify_all();
	}

	#[must_use = "asking does not stop anything, `halt` does"]
	pub fn is_halted(&self) -> bool {
		self.lock().halted
	}

	fn lock(&self) -> MutexGuard<'_, State> {
		self.shared
			.state
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
	}

	pub(crate) fn refuse(&self) -> io::Result<()> {
		if self.is_halted() {
			Err(halted())
		} else {
			Ok(())
		}
	}

	#[cfg(any(test, feature = "test"))]
	pub(crate) fn wait(&self) {
		drop(
			self.shared
				.changed
				.wait_while(self.lock(), |state| !state.halted)
				.unwrap_or_else(PoisonError::into_inner),
		);
	}
}

impl Entered {
	pub(crate) fn kill(&self) -> io::Result<()> {
		kill(self.group)
	}
}

impl Drop for Entered {
	fn drop(&mut self) {
		let mut state = self.halt.lock();
		if let Some(at) = state.group_list.iter().position(|each| *each == self.group) {
			let _: u32 = state.group_list.swap_remove(at);
		}
	}
}

pub(crate) fn halted() -> io::Error {
	io::Error::new(ErrorKind::Interrupted, "halted")
}

fn kill(group: u32) -> io::Result<()> {
	i32::try_from(group)
		.ok()
		.and_then(Pid::from_raw)
		.map_or(Ok(()), |pid| {
			kill_process_group(pid, Signal::KILL).map_err(io::Error::from)
		})
}
