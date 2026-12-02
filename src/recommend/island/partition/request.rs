use crate::declaration::Source;

pub(in crate::recommend::island) struct Request {
	pub recording: Vec<Source>,
	pub genre: Vec<String>,
}

impl Request {
	pub(in crate::recommend::island) const fn asked(&self) -> bool {
		!self.recording.is_empty() || !self.genre.is_empty()
	}
}
