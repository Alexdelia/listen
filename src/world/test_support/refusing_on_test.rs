use std::io::Write as _;

use super::refusing_on::RefusingOn;

#[test]
fn a_writer_refusing_a_word_takes_everything_else() {
	let mut writer = RefusingOn("island");

	writer.write_all(b"anything else").unwrap();
	writer.flush().unwrap();
}

#[test]
fn a_writer_refusing_a_word_refuses_what_says_it() {
	let error = RefusingOn("island")
		.write_all(b"no island index")
		.unwrap_err();

	assert_eq!(error.to_string(), "refused");
}
