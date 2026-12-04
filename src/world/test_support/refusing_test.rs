use std::io::Write as _;

use super::refusing::Refusing;

#[test]
fn a_refusing_writer_refuses_every_write() {
	let error = Refusing.write_all(b"anything").unwrap_err();

	assert_eq!(error.to_string(), "refused");
}

#[test]
fn a_refusing_writer_flushes_nothing_without_failing() {
	Refusing.flush().unwrap();
}
