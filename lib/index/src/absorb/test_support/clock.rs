use std::{
	fs,
	path::PathBuf,
	time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use listen_clock::{Clock, test_support::Manual};

const NOON_ON_INDEX_BUILT_DAY: u64 = 1_786_795_200;

pub(in crate::absorb) const INDEX_BUILT_ON: &str = "2026-08-15";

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

pub(in crate::absorb) fn fixed() -> Manual {
	Manual::at(
		UNIX_EPOCH
			.checked_add(Duration::from_secs(NOON_ON_INDEX_BUILT_DAY))
			.unwrap(),
	)
}
