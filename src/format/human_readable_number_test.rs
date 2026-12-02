use console::strip_ansi_codes;

use crate::format::human_readable_number::{split, text};

#[test]
fn a_small_number_is_left_alone() {
	assert_eq!(split(0), ("0".to_string(), ""));
	assert_eq!(split(7), ("7".to_string(), ""));
	assert_eq!(split(999), ("999".to_string(), ""));
}

#[test]
fn digit_below_a_million_are_grouped_by_three() {
	assert_eq!(split(1_000), ("1 000".to_string(), ""));
	assert_eq!(split(26_180), ("26 180".to_string(), ""));
	assert_eq!(split(100_000), ("100 000".to_string(), ""));
	assert_eq!(split(999_999), ("999 999".to_string(), ""));
}

#[test]
fn a_round_scaled_number_drops_its_fraction() {
	assert_eq!(split(1_000_000), ("1".to_string(), "M"));
	assert_eq!(split(2_000_000_000), ("2".to_string(), "B"));
	assert_eq!(split(5_000_000_000_000), ("5".to_string(), "T"));
}

#[test]
fn a_scaled_number_keeps_one_truncated_decimal() {
	assert_eq!(split(10_733_828), ("10.7".to_string(), "M"));
	assert_eq!(split(336_699_506), ("336.6".to_string(), "M"));
	assert_eq!(split(1_290_000_000), ("1.2".to_string(), "B"));
}

#[test]
fn truncating_never_carries_into_the_next_unit() {
	assert_eq!(split(999_999_999), ("999.9".to_string(), "M"));
}

#[test]
fn the_unit_follows_the_number_and_the_grouped_number_has_none() {
	assert_eq!(strip_ansi_codes(&text(1_000_000)), "1M");
	assert_eq!(text(1_000), "1 000".to_string());
}
