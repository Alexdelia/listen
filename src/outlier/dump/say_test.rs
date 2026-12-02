use crate::outlier::dump::say::at;

#[test]
fn a_timestamp_is_told_as_a_date_and_a_time() {
	assert_eq!(at(1_783_802_344), "2026-07-11 20:39".to_string());
}
