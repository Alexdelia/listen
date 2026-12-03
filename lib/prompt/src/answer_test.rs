use std::{
	fs::File,
	io::{Read as _, pipe},
};

use console::{Term, strip_ansi_codes};
use dialoguer::theme::ColorfulTheme;

use crate::{
	answer::{answered, report},
	yes_no::said,
};

#[test]
fn an_answer_is_reported_as_what_it_resolved_to() {
	let reported = answered(&ColorfulTheme::default(), "declare", &said(false));

	assert_eq!(strip_ansi_codes(&reported), "\u{2714} declare \u{b7} no");
}

#[test]
fn report_writes_the_answered_line_to_the_term() {
	let (mut written, writer) = pipe().expect("pipe opens");
	let null = File::open("/dev/null").expect("/dev/null opens");
	let term = Term::read_write_pair(null, writer);

	report(&term, &ColorfulTheme::default(), "declare", &said(true)).expect("report writes");
	drop(term);

	let mut line = String::new();
	written
		.read_to_string(&mut line)
		.map(drop)
		.expect("line is read");
	assert_eq!(strip_ansi_codes(&line), "\u{2714} declare \u{b7} yes\n");
}
