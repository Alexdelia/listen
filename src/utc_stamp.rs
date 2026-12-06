use jiff::{Timestamp, fmt::strtime, tz::Offset};

pub(crate) fn read(format: &str, stamp: &str) -> Option<Timestamp> {
	strtime::parse(format, stamp)
		.and_then(|parsed| parsed.to_datetime())
		.and_then(|at| Offset::UTC.to_timestamp(at))
		.ok()
}
