use std::{
	sync::Arc,
	time::{Duration, SystemTime},
};

use listen_clock::{Clock, test_support::Manual};

pub(in crate::recommend::forecast) const SHOWN_AT: &str = "1970-01-01T00:16:40Z";

const SECOND_SHOWN: u64 = 1000;

pub(in crate::recommend::forecast) fn clock() -> Arc<dyn Clock> {
	Arc::new(Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_add(Duration::from_secs(SECOND_SHOWN))
			.expect("the shown time is representable"),
	))
}
