use tiny_http::Header;

#[derive(Clone, Debug)]
pub struct Answer {
	pub body: Vec<u8>,
	pub header_list: Vec<Header>,
	pub rejected_list: Vec<String>,
	pub status: u16,
}

impl Answer {
	#[must_use = "the answer is moved in, only the returned one holds the header"]
	pub fn header(mut self, field: &str, value: &str) -> Self {
		match Header::from_bytes(field.as_bytes(), value.as_bytes()) {
			Ok(header) => self.header_list.push(header),
			Err(()) => self.rejected_list.push(field.to_owned()),
		}
		self
	}

	#[must_use = "an answer is sent only once a server is given it"]
	pub fn new(status: u16, body: &[u8]) -> Self {
		Self {
			body: body.to_vec(),
			header_list: Vec::new(),
			rejected_list: Vec::new(),
			status,
		}
	}
}
