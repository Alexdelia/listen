use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crate::clock::Clock;

#[derive(Clone, Copy, Debug)]
pub struct Wall;

impl Clock for Wall {
	fn now(&self) -> Instant {
		Instant::now()
	}

	fn sleep(&self, wait: Duration) {
		thread::sleep(wait);
	}

	fn system(&self) -> SystemTime {
		SystemTime::now()
	}
}
