use std::{
	error::Error,
	fmt,
	sync::{Arc, Mutex, MutexGuard, PoisonError},
	thread,
};

use tiny_http::{Request, Response};

type Failure = Box<dyn Error + Send + Sync>;

struct Header {
	field: String,
	value: String,
}

struct Received {
	header_list: Vec<Header>,
	path: String,
}

pub struct Server {
	origin: String,
	received: Arc<Mutex<Vec<Received>>>,
	socket: Arc<tiny_http::Server>,
}

impl Server {
	pub fn answering(status: u16, body: &[u8]) -> Result<Self, Failure> {
		tiny_http::Server::http("127.0.0.1:0").map(|bound| Self::started(bound, status, body))
	}

	#[must_use]
	pub fn origin(&self) -> &str {
		&self.origin
	}

	#[must_use]
	pub fn path_list(&self) -> Vec<String> {
		lock(&self.received)
			.iter()
			.map(|received| received.path.clone())
			.collect()
	}

	#[must_use]
	pub fn received(&self, name: &str) -> Vec<String> {
		lock(&self.received)
			.iter()
			.flat_map(|received| &received.header_list)
			.filter(|header| header.field.eq_ignore_ascii_case(name))
			.map(|header| header.value.clone())
			.collect()
	}

	fn started(bound: tiny_http::Server, status: u16, body: &[u8]) -> Self {
		let origin = format!("http://{}", bound.server_addr());
		let socket = Arc::new(bound);
		let received = Arc::new(Mutex::new(Vec::new()));
		let canned = body.to_vec();

		let serving = Arc::clone(&socket);
		let recording = Arc::clone(&received);
		drop(thread::spawn(move || {
			while let Ok(request) = serving.recv() {
				record(&recording, &request);
				drop(
					request
						.respond(Response::from_data(canned.as_slice()).with_status_code(status)),
				);
			}
		}));

		Self {
			origin,
			received,
			socket,
		}
	}

	#[must_use]
	pub fn url(&self) -> String {
		format!("{}/", self.origin)
	}
}

impl fmt::Debug for Server {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Server")
			.field("origin", &self.origin)
			.finish_non_exhaustive()
	}
}

impl Drop for Server {
	fn drop(&mut self) {
		self.socket.unblock();
	}
}

fn record(received: &Mutex<Vec<Received>>, request: &Request) {
	lock(received).push(Received {
		header_list: request
			.headers()
			.iter()
			.map(|header| Header {
				field: header.field.to_string(),
				value: header.value.to_string(),
			})
			.collect(),
		path: request.url().to_owned(),
	});
}

fn lock(received: &Mutex<Vec<Received>>) -> MutexGuard<'_, Vec<Received>> {
	received.lock().unwrap_or_else(PoisonError::into_inner)
}
