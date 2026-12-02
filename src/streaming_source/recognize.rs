use musicbrainz_rs::entity::url::Url;

use super::{StreamingSource, bandcamp};

const ALL: [StreamingSource; 4] = [
	StreamingSource::SoundCloud,
	StreamingSource::YouTube,
	StreamingSource::YouTubeMusic,
	StreamingSource::Bandcamp,
];

impl StreamingSource {
	fn serve(&self, url: &str) -> bool {
		match self {
			Self::Bandcamp => bandcamp::is_track(url),
			_ => url.starts_with(self.base_url().as_str()),
		}
	}
}

impl TryFrom<&str> for StreamingSource {
	type Error = &'static str;

	fn try_from(url: &str) -> Result<Self, Self::Error> {
		ALL.into_iter()
			.find(|source| source.serve(url))
			.ok_or("unsupported streaming source")
	}
}

impl TryFrom<&Url> for StreamingSource {
	type Error = &'static str;

	fn try_from(url: &Url) -> Result<Self, Self::Error> {
		Self::try_from(url.resource.as_str())
	}
}
