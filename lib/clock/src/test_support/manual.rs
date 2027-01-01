use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use crate::clock::Clock;

#[derive(Debug)]
struct State {
	now: Instant,
	slept: Vec<Duration>,
	system: SystemTime,
}

#[derive(Debug)]
pub struct Manual {
	state: Mutex<State>,
}

impl Manual {
	#[must_use = "only code handed the returned clock sees its time"]
	pub fn at(system: SystemTime) -> Self {
		Self {
			state: Mutex::new(State {
				now: Instant::now(),
				slept: Vec::new(),
				system,
			}),
		}
	}

	fn lock(&self) -> MutexGuard<'_, State> {
		self.state.lock().unwrap_or_else(PoisonError::into_inner)
	}

	pub fn slept(&self) -> Vec<Duration> {
		self.lock().slept.clone()
	}
}

impl Clock for Manual {
	fn now(&self) -> Instant {
		self.lock().now
	}

	fn sleep(&self, wait: Duration) {
		let mut state = self.lock();
		state.now = state.now.checked_add(wait).unwrap_or(state.now);
		state.system = state.system.checked_add(wait).unwrap_or(state.system);
		state.slept.push(wait);
	}

	fn system(&self) -> SystemTime {
		self.lock().system
	}
}
