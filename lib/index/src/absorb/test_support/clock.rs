use std::{
	fs,
	path::PathBuf,
	time::{Duration, Instant, SystemTime},
};

use listen_clock::{Clock, test_support::Manual};

use crate::test_support::clock::fixed;

pub(in crate::absorb) struct Tripwire {
	doomed: PathBuf,
	inner: Manual,
}

impl Tripwire {
	pub(in crate::absorb) fn over(doomed: PathBuf) -> Self {
		Self {
			doomed,
			inner: fixed(),
		}
	}
}

impl Clock for Tripwire {
	fn now(&self) -> Instant {
		self.inner.now()
	}

	fn sleep(&self, wait: Duration) {
		self.inner.sleep(wait);
	}

	fn system(&self) -> SystemTime {
		fs::remove_file(&self.doomed).unwrap();

		self.inner.system()
	}
}
