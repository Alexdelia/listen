use std::time::Duration;

use chrono::{DateTime, NaiveDateTime, Utc};
use listen_clock::Clock;
use ureq::http::HeaderMap;

pub(super) const ASCTIME: &str = "%a %b %e %H:%M:%S %Y";
pub(super) const FIXDATE: &str = "%a, %d %b %Y %H:%M:%S GMT";
pub(super) const RESET_IN: &str = "x-ratelimit-reset-in";
pub(super) const RETRY_AFTER: &str = "retry-after";
pub(super) const RFC_850: &str = "%A, %d-%b-%y %H:%M:%S GMT";

pub(super) fn asked(header: &str, clock: &dyn Clock) -> Option<Duration> {
	let trimmed = header.trim();

	seconds(trimmed)
		.or_else(|| date(trimmed, clock))
		.filter(|wait| !wait.is_zero())
}

pub(super) fn date(header: &str, clock: &dyn Clock) -> Option<Duration> {
	let at = [FIXDATE, RFC_850, ASCTIME]
		.into_iter()
		.find_map(|format| NaiveDateTime::parse_from_str(header, format).ok())?;

	at.and_utc()
		.signed_duration_since(DateTime::<Utc>::from(clock.system()))
		.to_std()
		.ok()
}

pub(super) fn said(headers: &HeaderMap) -> Option<&str> {
	headers
		.get(RETRY_AFTER)
		.or_else(|| headers.get(RESET_IN))?
		.to_str()
		.ok()
}

pub(super) fn seconds(header: &str) -> Option<Duration> {
	Some(Duration::from_secs(header.parse().ok()?))
}
