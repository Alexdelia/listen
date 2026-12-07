use std::time::UNIX_EPOCH;

use listen_clock::Clock;
use miette::{IntoDiagnostic as _, WrapErr as _};

pub(super) const SECOND_PER_DAY: u64 = 60 * 60 * 24;

pub(in crate::outlier) fn days_between(now: u64, timestamp: i64) -> u64 {
	let then = u64::try_from(timestamp).unwrap_or_default();

	now.saturating_sub(then).div_euclid(SECOND_PER_DAY)
}

pub(in crate::outlier) fn days_since(clock: &dyn Clock, timestamp: i64) -> miette::Result<u64> {
	now(clock).map(|second| days_between(second, timestamp))
}

pub(in crate::outlier) fn now(clock: &dyn Clock) -> miette::Result<u64> {
	clock
		.system()
		.duration_since(UNIX_EPOCH)
		.map(|since| since.as_secs())
		.into_diagnostic()
		.wrap_err("system clock is before the unix epoch")
}
