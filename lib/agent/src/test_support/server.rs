use std::{
	sync::{Arc, Mutex, MutexGuard, PoisonError},
	thread,
};

use tiny_http::{Request, Response};

struct Header {
	field: String,
	value: String,
}

pub(crate) struct Server {
	received: Arc<Mutex<Vec<Header>>>,
	server: Arc<tiny_http::Server>,
}

impl Server {
	pub(crate) fn answering(status: u16, body: &str) -> Self {
		let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("a loopback port"));
		let received = Arc::new(Mutex::new(Vec::new()));
		let canned = body.to_owned();

		let serving = Arc::clone(&server);
		let recording = Arc::clone(&received);
		drop(thread::spawn(move || {
			while let Ok(request) = serving.recv() {
				record(&recording, &request);
				request
					.respond(Response::from_string(canned.as_str()).with_status_code(status))
					.expect("the client reads the answer");
			}
		}));

		Self { received, server }
	}

	pub(crate) fn received(&self, name: &str) -> Vec<String> {
		lock(&self.received)
			.iter()
			.filter(|header| header.field.eq_ignore_ascii_case(name))
			.map(|header| header.value.clone())
			.collect()
	}

	pub(crate) fn url(&self) -> String {
		let address = self.server.server_addr().to_ip().expect("an ip address");

		format!("http://{address}/")
	}
}

impl Drop for Server {
	fn drop(&mut self) {
		self.server.unblock();
	}
}

fn record(received: &Mutex<Vec<Header>>, request: &Request) {
	lock(received).extend(request.headers().iter().map(|header| Header {
		field: header.field.to_string(),
		value: header.value.to_string(),
	}));
}

fn lock(received: &Mutex<Vec<Header>>) -> MutexGuard<'_, Vec<Header>> {
	received.lock().unwrap_or_else(PoisonError::into_inner)
}
