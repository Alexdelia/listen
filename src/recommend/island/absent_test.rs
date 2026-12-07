use console::strip_ansi_codes;

use crate::{recommend::island::absent::absent, world::test_support::Refusing};

#[test]
fn a_missing_index_tells_how_to_build_it() {
	let mut err = Vec::new();

	absent(&mut err).unwrap();

	assert_eq!(
		strip_ansi_codes(&String::from_utf8(err).unwrap()),
		"no island index, run --source island to build it\n"
	);
}

#[test]
fn a_writer_that_refuses_fails_the_notice() {
	assert!(absent(&mut Refusing).is_err());
}
