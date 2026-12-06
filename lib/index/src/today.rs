use jiff::tz::Offset;
use listen_clock::{Clock, timestamp};

pub(super) fn today(clock: &dyn Clock) -> String {
	Offset::UTC.to_datetime(timestamp(clock)).date().to_string()
}
