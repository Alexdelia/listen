use std::io::{Error, ErrorKind};

use crate::test_support::scratch::not_found_is_clean;

#[test]
fn a_directory_that_was_not_there_is_clean_already() {
	not_found_is_clean(Error::from(ErrorKind::NotFound)).unwrap();
}

#[test]
fn any_other_failure_to_clear_a_directory_is_kept() {
	let failed = not_found_is_clean(Error::from(ErrorKind::PermissionDenied)).unwrap_err();

	assert_eq!(failed.kind(), ErrorKind::PermissionDenied);
}
