use jiff::Timestamp;
use serde::Serialize;

use crate::recommend::rfc3339;

#[derive(Serialize)]
struct Shown {
	#[serde(serialize_with = "rfc3339::serialize")]
	at: Timestamp,
	#[serde(serialize_with = "rfc3339::serialize_option")]
	maybe: Option<Timestamp>,
}

fn written(nano: i32) -> String {
	let at = Timestamp::new(1_000, nano).unwrap();

	serde_json::to_value(Shown { at, maybe: None }).unwrap()["at"]
		.as_str()
		.unwrap_or_default()
		.to_owned()
}

#[test]
fn a_whole_second_is_written_without_a_fraction() {
	assert_eq!(written(0), "1970-01-01T00:16:40Z");
}

#[test]
fn a_fraction_is_written_in_the_fewest_of_three_six_or_nine_digits_that_hold_it() {
	assert_eq!(written(100_000_000), "1970-01-01T00:16:40.100Z");
	assert_eq!(written(120_000), "1970-01-01T00:16:40.000120Z");
	assert_eq!(written(1), "1970-01-01T00:16:40.000000001Z");
}

#[test]
fn a_time_before_the_epoch_keeps_its_fraction() {
	let at = Timestamp::new(-1, -500_000_000).unwrap();

	let value = serde_json::to_value(Shown {
		at,
		maybe: Some(at),
	})
	.unwrap();

	assert_eq!(value["at"], "1969-12-31T23:59:58.500Z");
	assert_eq!(value["maybe"], "1969-12-31T23:59:58.500Z");
}

#[test]
fn no_time_is_written_as_null() {
	let at = Timestamp::UNIX_EPOCH;

	let value = serde_json::to_value(Shown { at, maybe: None }).unwrap();

	assert!(value["maybe"].is_null());
}
