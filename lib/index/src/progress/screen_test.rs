use crate::progress::{Measure, ended, say, waiting_bar};

#[test]
fn a_line_said_is_written_whole_with_its_newline() {
	let mut out = Vec::new();

	say(&mut out, "hello").unwrap();

	assert_eq!(out, b"hello\n");
}

#[test]
fn a_line_can_be_given_as_an_owned_string() {
	let mut out = Vec::new();

	say(&mut out, format!("{}-{}", "owned", 1_u8)).unwrap();

	assert_eq!(out, b"owned-1\n");
}

#[test]
fn a_line_said_while_a_bar_is_shown_still_reaches_the_writer() {
	let bar = waiting_bar(Measure::Step(1), "stage").unwrap();
	let mut out = Vec::new();

	say(&mut out, "between bars").unwrap();
	ended(&bar);

	assert_eq!(out, b"between bars\n");
}

#[test]
fn a_writer_that_cannot_take_the_line_fails_the_say() {
	let mut full: &mut [u8] = &mut [];

	let failed = say(&mut full, "dropped").unwrap_err();

	assert_eq!(failed.to_string(), "failed to write whole buffer");
}
