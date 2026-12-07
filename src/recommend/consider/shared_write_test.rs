use std::io::Write as _;

use crate::{recommend::consider::shared_write::SharedWrite, world::test_support::Refusing};

#[test]
fn every_handle_on_a_shared_writer_writes_into_it_in_order() {
	let mut out = Vec::new();

	{
		let shared = SharedWrite::new(&mut out);
		let (mut first, mut second) = (&shared, &shared);

		first.write_all(b"shown ").unwrap();
		second.write_all(b"matched").unwrap();
		first.flush().unwrap();
	}

	assert_eq!(out, b"shown matched");
}

#[test]
fn a_shared_writer_refuses_what_its_writer_refuses() {
	let mut out = Refusing;
	let shared = SharedWrite::new(&mut out);

	assert_eq!(
		(&shared).write_all(b"anything").unwrap_err().to_string(),
		"refused"
	);
}
