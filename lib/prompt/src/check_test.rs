use crate::{check::checked, test_support::no_terminal::no_terminal};

#[test]
fn a_checkbox_with_no_terminal_to_read_refuses_instead_of_failing_mid_draw() {
	let e = checked(&no_terminal(), "genre", &[String::from("pop")])
		.expect_err("no terminal is refused");

	assert!(format!("{e:?}").contains("no terminal"));
}
