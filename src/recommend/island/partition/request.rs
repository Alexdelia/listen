use crate::declaration::Source;

pub(in crate::recommend::island) struct Request {
	pub genre: Vec<String>,
	pub recording: Vec<Source>,
}

impl Request {
	pub(in crate::recommend::island) const fn asked(&self) -> bool {
		!self.recording.is_empty() || !self.genre.is_empty()
	}
}
