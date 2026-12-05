use crate::r#match::duration::{fmt, round_sec};

#[test]
fn milliseconds_below_half_a_second_round_down() {
	assert_eq!(round_sec(239_499), 239);
}

#[test]
fn milliseconds_from_half_a_second_round_up() {
	assert_eq!(round_sec(239_500), 240);
}

#[test]
fn the_longest_length_rounds_without_overflowing() {
	assert_eq!(round_sec(u32::MAX), 4_294_967);
}

#[test]
fn seconds_read_as_minutes_and_padded_seconds() {
	assert_eq!(fmt(Some(239)), "3:59");
	assert_eq!(fmt(Some(5)), "0:05");
}

#[test]
fn an_unknown_or_negative_duration_reads_as_question_marks() {
	assert_eq!(fmt(None), "?:??");
	assert_eq!(fmt(Some(-1)), "?:??");
}
