use std::cmp::Ordering;

use crate::dump::{compare, reach};

const EARLIER: &str = "2026-07-12 00:00:04.001868+00:00";
const LATER: &str = "2026-08-22 00:00:02.641933+00:00";

#[test]
fn a_timestamp_reaches_the_key_it_is_ordered_by() {
	assert_eq!(reach(EARLIER).unwrap(), 20_260_712_000_004);
}

#[test]
fn a_timestamp_that_is_not_one_cannot_be_reached_and_says_how_to_start_over() {
	let error = reach("LATEST").unwrap_err();

	assert_eq!(error.to_string(), "cannot read the timestamp LATEST");
	assert_eq!(
		error.help().map(|help| help.to_string()),
		Some("delete the index to build it again from a dump".to_owned())
	);
}

#[test]
fn timestamps_compare_by_what_they_reach() {
	assert_eq!(compare(EARLIER, LATER), Some(Ordering::Less));
	assert_eq!(compare(LATER, EARLIER), Some(Ordering::Greater));
	assert_eq!(compare(EARLIER, EARLIER), Some(Ordering::Equal));
}

#[test]
fn a_timestamp_that_cannot_be_read_compares_with_nothing() {
	assert_eq!(compare("LATEST", EARLIER), None);
	assert_eq!(compare(EARLIER, "LATEST"), None);
}
