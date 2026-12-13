use std::{
	io::{self, Read},
	thread,
};

pub(crate) fn complaint(
	stderr: Option<Box<dyn Read + Send>>,
) -> Option<thread::JoinHandle<String>> {
	let err = stderr?;

	Some(thread::spawn(move || {
		io::read_to_string(err)
			.unwrap_or_default()
			.trim()
			.to_owned()
	}))
}
