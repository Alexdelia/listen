use console::strip_ansi_codes;
use dialoguer::theme::ColorfulTheme;

use crate::{answer::answered, yes_no::said};

#[test]
fn an_answer_is_reported_as_what_it_resolved_to() {
	let reported = answered(&ColorfulTheme::default(), "declare", &said(false));

	assert_eq!(strip_ansi_codes(&reported), "✔ declare · no");
}
