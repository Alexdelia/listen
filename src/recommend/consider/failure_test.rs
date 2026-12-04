use miette::miette;

use crate::{recommend::consider::failure::notice, world::test_support::Refusing};

#[test]
fn a_failure_is_told_on_its_own_line() {
	let mut err = Vec::new();

	notice(&mut err, &miette!("no link found")).expect("a writer that takes it");

	let text = String::from_utf8(err).expect("utf8");
	assert!(text.contains("no link found"), "{text}");
	assert!(text.ends_with('\n'), "{text}");
}

#[test]
fn a_writer_that_refuses_fails_the_notice() {
	assert!(notice(&mut Refusing, &miette!("no link found")).is_err());
}
