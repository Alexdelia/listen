use std::io::Read;

use crate::progress::child::complaint;

fn piped(text: &'static [u8]) -> Box<dyn Read + Send> {
	Box::new(text)
}

#[test]
fn what_a_program_complained_about_is_read_off_its_stderr() {
	let said = complaint(Some(piped(b"no such module\n"))).and_then(|read| read.join().ok());

	assert_eq!(said, Some("no such module".to_owned()));
}

#[test]
fn a_program_that_said_nothing_complains_of_nothing() {
	let said = complaint(Some(piped(b""))).and_then(|read| read.join().ok());

	assert_eq!(said, Some(String::new()));
}

#[test]
fn a_program_with_no_stderr_has_nothing_to_complain_through() {
	assert!(complaint(None).is_none());
}

#[test]
fn a_stderr_that_is_not_text_complains_of_nothing() {
	let said = complaint(Some(piped(&[0xff, 0xfe]))).and_then(|read| read.join().ok());

	assert_eq!(said, Some(String::new()));
}
