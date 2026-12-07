use std::path::Path;

use serde::{Serialize, Serializer, ser::SerializeStruct as _};

use crate::{declaration::Source, library::tag};

#[derive(Clone)]
pub(super) struct Labelled {
	label: Option<String>,
	mbid: Source,
}

impl Labelled {
	pub(super) const fn mbid(&self) -> Source {
		self.mbid
	}

	pub(super) const fn new(mbid: Source, label: Option<String>) -> Self {
		Self { label, mbid }
	}

	pub(super) fn read(self, recording: &Path) -> Self {
		Self::new(
			self.mbid,
			Some(tag::plain_label_in(recording, self.mbid)).filter(|text| !text.is_empty()),
		)
	}
}

impl Serialize for Labelled {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: Serializer,
	{
		let mut state = serializer.serialize_struct("Labelled", 2)?;
		state.serialize_field("mbid", &self.mbid)?;
		state.serialize_field("label", &self.label)?;
		state.end()
	}
}
