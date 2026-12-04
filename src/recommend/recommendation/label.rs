use std::path::Path;

use super::{Near, Origin, Recommendation};

impl Near {
	fn labelled(self, recording: &Path) -> Self {
		Self {
			recording: self.recording.read(recording),
			..self
		}
	}
}

impl Recommendation {
	pub(in crate::recommend) fn labelled(self, recording: &Path) -> Self {
		Self {
			origin: labelled_origin(self.origin, recording),
			..self
		}
	}
}

fn labelled_origin(origin: Origin, recording: &Path) -> Origin {
	let Origin::Forecast {
		expected,
		near,
		position,
		raw,
		redundancy,
		support,
		worth,
	} = origin
	else {
		return origin;
	};

	Origin::Forecast {
		expected,
		near: near
			.into_iter()
			.map(|each| each.labelled(recording))
			.collect(),
		position,
		raw,
		redundancy,
		support,
		worth,
	}
}
