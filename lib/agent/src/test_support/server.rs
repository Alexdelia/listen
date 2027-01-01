use std::{
	collections::VecDeque,
	error::Error,
	fmt, fs,
	io::Cursor,
	path::Path,
	sync::{Arc, Mutex},
	thread,
};

use tiny_http::{Request, Response};

use super::{
	answer::Answer,
	received::{Received, lock, record},
};

type Failure = Box<dyn Error + Send + Sync>;

type Next = Box<dyn FnMut(&Request) -> Answer + Send>;

pub struct Server {
	origin: String,
	received: Arc<Mutex<Vec<Received>>>,
	socket: Arc<tiny_http::Server>,
}

impl Server {
	pub fn answering(status: u16, body: &[u8]) -> Result<Self, Failure> {
		let answer = Answer::new(status, body);

		Self::bound(Box::new(move |_| answer.clone()))
	}

	#[must_use = "the received bodies prove nothing until they are asserted on"]
	pub fn body_list(&self) -> Vec<String> {
		lock(&self.received)
			.iter()
			.map(|received| String::from_utf8_lossy(&received.body).into_owned())
			.collect()
	}

	fn bound(next: Next) -> Result<Self, Failure> {
		tiny_http::Server::http("127.0.0.1:0").map(|socket| Self::started(socket, next))
	}

	pub fn in_turn(answer_list: Vec<Answer>) -> Result<Self, Failure> {
		if let Some(field) = answer_list
			.iter()
			.flat_map(|answer| &answer.rejected_list)
			.next()
		{
			return Err(format!("the answer header {field} is not a valid header").into());
		}

		let mut queue = VecDeque::from(answer_list);

		Self::bound(Box::new(move |_| {
			queue.pop_front().unwrap_or_else(exhausted)
		}))
	}

	#[must_use = "the received methods prove nothing until they are asserted on"]
	pub fn method_list(&self) -> Vec<String> {
		lock(&self.received)
			.iter()
			.map(|received| received.method.clone())
			.collect()
	}

	#[must_use = "the port is picked at bind, only the origin tells where to send a request"]
	pub fn origin(&self) -> &str {
		&self.origin
	}

	#[must_use = "the received paths prove nothing until they are asserted on"]
	pub fn path_list(&self) -> Vec<String> {
		lock(&self.received)
			.iter()
			.map(|received| received.path.clone())
			.collect()
	}

	pub fn ranged(body: &[u8]) -> Result<Self, Failure> {
		let whole = body.to_vec();

		Self::bound(Box::new(move |request| sliced(request, &whole)))
	}

	pub fn ranging(dir: &Path) -> Result<Self, Failure> {
		let root = dir.to_owned();

		Self::bound(Box::new(move |request| {
			let name = request
				.url()
				.rsplit('/')
				.next()
				.unwrap_or_default()
				.to_owned();

			fs::read(root.join(name))
				.map_or_else(|_| Answer::new(404, b""), |body| sliced(request, &body))
		}))
	}

	#[must_use = "the received headers prove nothing until they are asserted on"]
	pub fn received(&self, name: &str) -> Vec<String> {
		lock(&self.received)
			.iter()
			.flat_map(|received| &received.header_list)
			.filter(|header| header.field.eq_ignore_ascii_case(name))
			.map(|header| header.value.clone())
			.collect()
	}

	pub fn serving(next: Next) -> Result<Self, Failure> {
		Self::bound(next)
	}

	fn started(bound: tiny_http::Server, mut next: Next) -> Self {
		let origin = format!("http://{}", bound.server_addr());
		let socket = Arc::new(bound);
		let received = Arc::new(Mutex::new(Vec::new()));

		let serving = Arc::clone(&socket);
		let recording = Arc::clone(&received);
		drop(thread::spawn(move || {
			while let Ok(mut request) = serving.recv() {
				record(&recording, &mut request);
				let answer = next(&request);
				drop(request.respond(response(answer)));
			}
		}));

		Self {
			origin,
			received,
			socket,
		}
	}

	#[must_use = "the port is picked at bind, only the url tells where to send a request"]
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

fn exhausted() -> Answer {
	Answer::new(500, b"no answer left")
}

fn response(answer: Answer) -> Response<Cursor<Vec<u8>>> {
	answer.header_list.into_iter().fold(
		Response::from_data(answer.body).with_status_code(answer.status),
		Response::with_header,
	)
}

fn sliced(request: &Request, body: &[u8]) -> Answer {
	let Some((start, end)) = span(request, body.len()) else {
		return Answer::new(200, body);
	};
	let Some(slice) = body.get(start..=end) else {
		return Answer::new(416, b"");
	};

	Answer::new(206, slice).header(
		"content-range",
		&format!("bytes {start}-{end}/{len}", len = body.len()),
	)
}

fn span(request: &Request, len: usize) -> Option<(usize, usize)> {
	let value = request
		.headers()
		.iter()
		.find(|header| header.field.to_string().eq_ignore_ascii_case("range"))?
		.value
		.as_str()
		.to_owned();
	let (from, to) = value.strip_prefix("bytes=")?.split_once('-')?;
	let start: usize = from.parse().ok()?;
	let end: usize = to.parse().ok()?;

	Some((start, end.min(len.checked_sub(1)?)))
}
