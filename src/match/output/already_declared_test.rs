use console::{strip_ansi_codes, style};

use crate::{
	format::q_style, r#match::output::already_declared::already_declared,
	world::test_support::Refusing,
};

fn said(written: &str) -> String {
	let mut out = Vec::new();

	already_declared(&mut out, written).unwrap();

	String::from_utf8(out).unwrap()
}

#[test]
fn a_declared_q_is_said_after_already_declared() {
	assert_eq!(strip_ansi_codes(&said("3")), "already declared q3\n");
}

#[test]
fn a_q_still_unknown_is_said_as_written() {
	assert_eq!(strip_ansi_codes(&said("?")), "already declared q?\n");
}

#[test]
fn a_q_is_styled_by_its_value() {
	assert_eq!(
		said("4"),
		format!(
			"{} {}\n",
			style("already declared").bold(),
			q_style(4).apply_to("q4")
		)
	);
}

#[test]
fn a_q_that_does_not_parse_is_dimmed() {
	assert_eq!(
		said("?"),
		format!(
			"{} {}\n",
			style("already declared").bold(),
			style("q?").dim()
		)
	);
}

#[test]
fn a_refused_line_is_an_error() {
	assert_eq!(
		already_declared(&mut Refusing, "3")
			.unwrap_err()
			.to_string(),
		"refused"
	);
}
