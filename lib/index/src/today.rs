use chrono::{DateTime, Utc};
use listen_clock::Clock;

pub(super) fn today(clock: &dyn Clock) -> String {
	DateTime::<Utc>::from(clock.system())
		.date_naive()
		.to_string()
}
