use std::time::{Duration, UNIX_EPOCH};

use super::manual::Manual;

const PAST_YEAR_9999: Duration = Duration::from_hours(70_389_528);
const BEFORE_YEAR_MINUS_9999: Duration = Duration::from_secs(400_000_000_000);

#[must_use]
pub fn before_jiff_range() -> Manual {
	Manual::at(
		UNIX_EPOCH
			.checked_sub(BEFORE_YEAR_MINUS_9999)
			.unwrap_or(UNIX_EPOCH),
	)
}

#[must_use]
pub fn past_jiff_range() -> Manual {
	Manual::at(UNIX_EPOCH.checked_add(PAST_YEAR_9999).unwrap_or(UNIX_EPOCH))
}
