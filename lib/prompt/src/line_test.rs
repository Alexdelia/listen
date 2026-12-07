use std::cell::Cell;

use crate::{
	line::{line, parsed, typed},
	test_support::{no_terminal::no_terminal, typing::typing},
};

fn even(text: &str) -> Result<u32, String> {
	let number = text.parse::<u32>().map_err(|error| error.to_string())?;

	if number % 2 == 0 {
		Ok(number)
	} else {
		Err(format!("{number} is odd"))
	}
}

#[test]
fn a_typed_line_is_trimmed() {
	assert_eq!(typed("  abc123 \n"), Ok("abc123"));
}

#[test]
fn a_blank_line_is_refused() {
	assert_eq!(typed("   "), Err("nothing typed"));
	assert_eq!(typed(""), Err("nothing typed"));
}

#[test]
fn line_returns_the_trimmed_typed_text() {
	let (_keyboard, term) = typing("  abc123 \n").expect("the keystroke is typed");

	assert_eq!(line(&term, "code").expect("line reads"), "abc123");
}

#[test]
fn line_refuses_an_empty_line_then_takes_the_next() {
	let (_keyboard, term) = typing("\nabc\n").expect("the keystroke is typed");

	assert_eq!(line(&term, "code").expect("line reads"), "abc");
}

#[test]
fn line_without_a_terminal_is_an_error() {
	let error = line(&no_terminal(), "code").expect_err("no terminal is refused");

	assert!(format!("{error:?}").contains("cannot read stdin"));
}

#[test]
fn parsed_reports_the_parsed_value() {
	let (_keyboard, term) = typing("42\n").expect("the keystroke is typed");

	assert_eq!(parsed(&term, "even", even).expect("parsed reads"), 42);
}

#[test]
fn parsed_retries_until_the_text_parses() {
	let (_keyboard, term) = typing("7\nx\n8\n").expect("the keystroke is typed");

	assert_eq!(parsed(&term, "even", even).expect("parsed reads"), 8);
}

#[test]
fn parsed_parses_each_typed_line_once() {
	let (_keyboard, term) = typing("2\n").expect("the keystroke is typed");
	let calls = Cell::new(0_u32);

	let value = parsed(&term, "even", |text| {
		calls.set(calls.get() + 1);
		even(text)
	})
	.expect("parsed reads");

	assert_eq!((value, calls.get()), (2, 1));
}

#[test]
fn parsed_without_a_terminal_is_an_error() {
	let error = parsed(&no_terminal(), "even", even).expect_err("no terminal is refused");

	assert!(format!("{error:?}").contains("cannot read stdin"));
}
