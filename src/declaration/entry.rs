use serde::{
	Deserialize, Deserializer, Serialize, Serializer, de::Error as _, ser::SerializeStruct as _,
};

use super::{Q_MAX, Quality, Source};

const NAME: &str = "Entry";
const FIELD_COUNT: usize = 3;

#[derive(Debug, Deserialize)]
pub(crate) struct Entry {
	pub playlist: Vec<String>,
	#[serde(rename = "q", deserialize_with = "bounded_quality")]
	pub quality: Quality,
	#[serde(rename = "s")]
	pub source: Source,
}

impl Serialize for Entry {
	fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
	where
		S: Serializer,
	{
		let mut written = serializer.serialize_struct(NAME, FIELD_COUNT)?;
		written.serialize_field("s", &self.source)?;
		written.serialize_field("q", &self.quality)?;
		written.serialize_field("playlist", &self.playlist)?;
		written.end()
	}
}

fn bounded_quality<'de, D>(deserializer: D) -> Result<Quality, D::Error>
where
	D: Deserializer<'de>,
{
	let quality = Quality::deserialize(deserializer)?;

	if quality > Q_MAX {
		return Err(D::Error::custom(format!(
			"q{quality} out of range 0..={Q_MAX}"
		)));
	}

	Ok(quality)
}
