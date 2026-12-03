use std::io::Write as _;

use crate::complaint::Complaint;

#[test]
fn writes_to_stderr() {
	assert_eq!(
		Complaint.write(b"").unwrap(),
		0,
		"empty write reaches stderr"
	);
}

#[test]
fn flushes_stderr() {
	Complaint.flush().unwrap();
}
