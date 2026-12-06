use std::time::{SystemTime, UNIX_EPOCH};

use jiff::{Timestamp, tz::Offset};
use listen_clock::Clock;

pub(super) fn today(clock: &dyn Clock) -> String {
	Offset::UTC
		.to_datetime(clamped_into_jiff_range(clock.system()))
		.date()
		.to_string()
}

fn clamped_into_jiff_range(system: SystemTime) -> Timestamp {
	Timestamp::try_from(system).unwrap_or(if system < UNIX_EPOCH {
		Timestamp::MIN
	} else {
		Timestamp::MAX
	})
}
