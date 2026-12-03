use std::io::{self, Read};

use super::{
	line::{lined, needle},
	test_support::{LINE, OTHER, lines},
};

struct Broken;

impl Read for Broken {
	fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
		Err(io::Error::other("broken"))
	}
}

#[test]
fn a_listen_dumped_under_a_name_gives_the_number_it_was_listened_under() {
	assert_eq!(
		lined(&mut lines(&[OTHER, LINE]).as_bytes(), "Alexdelia").unwrap(),
		Some(35598)
	);
}

#[test]
fn a_name_nobody_listened_under_is_named_by_nothing() {
	assert_eq!(
		lined(&mut lines(&[OTHER, LINE]).as_bytes(), "nobody").unwrap(),
		None
	);
}

#[test]
fn a_name_another_name_merely_starts_with_is_not_a_match() {
	assert_eq!(
		lined(&mut lines(&[LINE]).as_bytes(), "Alexdel").unwrap(),
		None
	);
}

#[test]
fn a_line_that_is_no_listen_is_read_past() {
	assert_eq!(
		lined(
			&mut lines(&["not json at all", OTHER, LINE]).as_bytes(),
			"Alexdelia"
		)
		.unwrap(),
		Some(35598)
	);
}

#[test]
fn a_line_mentioning_the_name_without_being_a_listen_is_read_past() {
	let mention = r#"{"user_name":"Alexdelia", cut off"#;

	assert_eq!(
		lined(&mut lines(&[mention, LINE]).as_bytes(), "Alexdelia").unwrap(),
		Some(35598)
	);
}

#[test]
fn a_listen_that_only_carries_the_name_deeper_in_is_read_past() {
	let nested =
		r#"{"user_id":9,"user_name":"someone","track_metadata":{"user_name":"Alexdelia"}}"#;

	assert_eq!(
		lined(&mut lines(&[nested, LINE]).as_bytes(), "Alexdelia").unwrap(),
		Some(35598)
	);
}

#[test]
fn a_listen_without_its_closing_newline_is_still_read() {
	assert_eq!(
		lined(&mut LINE.as_bytes(), "Alexdelia").unwrap(),
		Some(35598)
	);
}

#[test]
fn a_name_carrying_what_json_escapes_is_looked_for_as_it_is_written() {
	assert_eq!(needle(r#"quo"te"#), r#""user_name":"quo\"te""#);
}

#[test]
fn a_source_that_cannot_be_read_is_an_error() {
	let error = lined(&mut Broken, "Alexdelia").err().unwrap();

	assert_eq!(error.to_string(), "broken");
}
