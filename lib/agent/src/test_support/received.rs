use std::sync::{Mutex, MutexGuard, PoisonError};

use tiny_http::Request;

pub(super) struct Header {
	pub field: String,
	pub value: String,
}

pub(super) struct Received {
	pub body: Vec<u8>,
	pub header_list: Vec<Header>,
	pub method: String,
	pub path: String,
}

pub(super) fn record(received: &Mutex<Vec<Received>>, request: &mut Request) {
	let mut body = Vec::new();
	drop(request.as_reader().read_to_end(&mut body));

	lock(received).push(Received {
		body,
		header_list: request
			.headers()
			.iter()
			.map(|header| Header {
				field: header.field.to_string(),
				value: header.value.to_string(),
			})
			.collect(),
		method: request.method().to_string(),
		path: request.url().to_owned(),
	});
}

pub(super) fn lock(received: &Mutex<Vec<Received>>) -> MutexGuard<'_, Vec<Received>> {
	received.lock().unwrap_or_else(PoisonError::into_inner)
}
