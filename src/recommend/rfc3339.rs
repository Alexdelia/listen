use jiff::{Timestamp, fmt::temporal::DateTimePrinter};
use serde::{Serialize as _, Serializer};

const NANO_PER_MILLI: i32 = 1_000_000;
const NANO_PER_MICRO: i32 = 1_000;

pub(in crate::recommend) fn serialize<S>(at: &Timestamp, serializer: S) -> Result<S::Ok, S::Error>
where
	S: Serializer,
{
	serializer.serialize_str(&written(*at))
}

pub(in crate::recommend) fn serialize_option<S, T>(at: &T, serializer: S) -> Result<S::Ok, S::Error>
where
	S: Serializer,
	T: Copy + Into<Option<Timestamp>>,
{
	(*at).into().map(written).serialize(serializer)
}

fn written(at: Timestamp) -> String {
	DateTimePrinter::new()
		.precision(Some(fraction_digit(at.subsec_nanosecond())))
		.timestamp_to_string(&at)
}

const fn fraction_digit(nano: i32) -> u8 {
	if nano == 0 {
		0
	} else if nano % NANO_PER_MILLI == 0 {
		3
	} else if nano % NANO_PER_MICRO == 0 {
		6
	} else {
		9
	}
}
