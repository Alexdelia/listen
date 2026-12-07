use crate::{declaration::Source, recommend::island::partition::Request};

fn request(recording: usize, genre: usize) -> Request {
	Request {
		recording: (0..recording)
			.map(|byte| Source::from_bytes([u8::try_from(byte).unwrap_or_default(); 16]))
			.collect(),
		genre: (0..genre).map(|token| token.to_string()).collect(),
	}
}

#[test]
fn no_flag_is_no_request() {
	assert!(!request(0, 0).asked());
	assert!(request(1, 0).asked());
	assert!(request(0, 1).asked());
	assert!(request(1, 1).asked());
}
