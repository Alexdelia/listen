use std::time::{SystemTime, UNIX_EPOCH};

use jiff::Timestamp;

use crate::clock::Clock;

pub fn timestamp(clock: &dyn Clock) -> Timestamp {
	clamped_into_jiff_range(clock.system())
}

fn clamped_into_jiff_range(system: SystemTime) -> Timestamp {
	Timestamp::try_from(system).unwrap_or(if system < UNIX_EPOCH {
		Timestamp::MIN
	} else {
		Timestamp::MAX
	})
}
