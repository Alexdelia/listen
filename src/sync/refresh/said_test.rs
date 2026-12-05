use miette::miette;

use crate::{
	sync::refresh::said::said,
	world::test_support::{Refusing, RefusingOn},
};

fn shown(error: &miette::Report) -> String {
	format!("{error:?}")
}

#[test]
fn nothing_is_said_without_error() {
	let mut err = Vec::new();

	said(&[], &mut err).expect("nothing to say");

	assert_eq!(err, Vec::<u8>::new());
}

#[test]
fn every_error_is_said_under_one_heading() {
	let error_list = [miette!("first"), miette!("second")];
	let mut err = Vec::new();

	said(&error_list, &mut err).expect("the errors are said");

	assert_eq!(
		String::from_utf8(err).expect("utf8"),
		format!(
			"\n\nerrors:\n\n{}\n{}\n",
			shown(&error_list[0]),
			shown(&error_list[1])
		)
	);
}

#[test]
fn a_heading_that_cannot_be_written_is_an_error() {
	assert!(said(&[miette!("first")], &mut Refusing).is_err());
}

#[test]
fn an_error_that_cannot_be_written_is_an_error() {
	assert!(said(&[miette!("first")], &mut RefusingOn("first")).is_err());
}
