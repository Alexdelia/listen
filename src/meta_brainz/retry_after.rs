use std::time::Duration;

use jiff::Timestamp;
use listen_clock::Clock;
use ureq::http::HeaderMap;

use crate::utc_stamp;

pub(super) const ASCTIME: &str = "%a %b %e %H:%M:%S %Y";
pub(super) const FIXDATE: &str = "%a, %d %b %Y %H:%M:%S GMT";
pub(super) const RESET_IN: &str = "x-ratelimit-reset-in";
pub(super) const RETRY_AFTER: &str = "retry-after";
pub(super) const RFC_850: &str = "%A, %d-%b-%y %H:%M:%S GMT";
pub(super) const RFC_850_ABBREVIATED: &str = "%a, %d-%b-%y %H:%M:%S GMT";

pub(super) fn asked(header: &str, clock: &dyn Clock) -> Option<Duration> {
	let trimmed = header.trim();

	seconds(trimmed)
		.or_else(|| date(trimmed, clock))
		.filter(|wait| !wait.is_zero())
}

pub(super) fn date(header: &str, clock: &dyn Clock) -> Option<Duration> {
	let at = [FIXDATE, RFC_850, RFC_850_ABBREVIATED, ASCTIME]
		.into_iter()
		.find_map(|format| utc_stamp::read(format, header))?;
	let now = Timestamp::try_from(clock.system()).ok()?;

	Duration::try_from(at.duration_since(now)).ok()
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
