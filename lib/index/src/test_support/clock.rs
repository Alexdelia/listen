use std::time::{Duration, UNIX_EPOCH};

use listen_clock::test_support::Manual;

const NOON_ON_INDEX_BUILT_DAY: u64 = 1_786_795_200;

pub(crate) const INDEX_BUILT_ON: &str = "2026-08-15";

pub(crate) fn fixed() -> Manual {
	Manual::at(
		UNIX_EPOCH
			.checked_add(Duration::from_secs(NOON_ON_INDEX_BUILT_DAY))
			.unwrap(),
	)
}
