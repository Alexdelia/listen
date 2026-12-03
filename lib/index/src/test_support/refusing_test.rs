use std::io::Write as _;

use super::refusing::Refusing;

#[test]
fn a_writer_refuses_the_word_it_was_told_to_refuse() {
	let mut out = Refusing::to_say("forbidden");

	let refused = out.write_all(b"a forbidden word").unwrap_err();

	assert_eq!(refused.to_string(), "refused to say forbidden");
}

#[test]
fn a_writer_takes_everything_else() {
	let mut out = Refusing::to_say("forbidden");

	out.write_all(b"anything else").unwrap();

	out.flush().unwrap();
	assert_eq!(out.accepted(), b"anything else");
}
