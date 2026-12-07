use std::io::Write as _;

use miette::IntoDiagnostic as _;

use crate::recommend::island::test_support::LineLimit;

#[test]
fn a_writer_accepts_as_many_lines_as_its_limit() {
	let mut out = LineLimit::after(2);

	writeln!(out, "one").unwrap();
	writeln!(out, "two").unwrap();
	assert!(writeln!(out, "three").is_err());
}

#[test]
fn a_line_made_of_several_writes_counts_once() {
	let mut out = LineLimit::after(1);

	write!(out, "one ").unwrap();
	writeln!(out, "line").unwrap();
	out.flush().unwrap();
	assert!(write!(out, "next").is_err());
}

#[test]
fn the_room_needed_is_the_lines_a_print_writes() {
	assert_eq!(
		LineLimit::needed(|out| {
			writeln!(out, "one").into_diagnostic()?;
			writeln!(out, "two").into_diagnostic()
		}),
		2
	);
}
