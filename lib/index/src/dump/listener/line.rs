use std::io::{BufRead as _, BufReader, Read};

use miette::IntoDiagnostic as _;
use serde::Deserialize;

const READ: usize = 64 * 1024;

#[derive(Deserialize)]
struct Listener {
	user_id: u32,
	user_name: String,
}

pub(super) fn lined(read: &mut dyn Read, username: &str) -> miette::Result<Option<u32>> {
	let needle = needle(username);
	let mut reader = BufReader::with_capacity(READ, read);
	let mut line = Vec::new();

	loop {
		line.clear();

		if reader.read_until(b'\n', &mut line).into_diagnostic()? == 0 {
			return Ok(None);
		}

		if !String::from_utf8_lossy(&line).contains(&needle) {
			continue;
		}

		if let Ok(listener) = serde_json::from_slice::<Listener>(&line)
			&& listener.user_name == username
		{
			return Ok(Some(listener.user_id));
		}
	}
}

pub(super) fn needle(username: &str) -> String {
	format!(
		"\"user_name\":{quoted}",
		quoted = serde_json::Value::from(username)
	)
}
