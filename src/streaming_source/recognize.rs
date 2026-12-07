use musicbrainz_rs::entity::url::Url;

use super::{StreamingSource, bandcamp};

const ALL: [StreamingSource; 4] = [
	StreamingSource::SoundCloud,
	StreamingSource::YouTube,
	StreamingSource::YouTubeMusic,
	StreamingSource::Bandcamp,
];

impl TryFrom<&str> for StreamingSource {
	type Error = &'static str;

	fn try_from(url: &str) -> Result<Self, Self::Error> {
		ALL.into_iter()
			.find(|source| serve(source, url))
			.ok_or("unsupported streaming source")
	}
}

impl TryFrom<&Url> for StreamingSource {
	type Error = &'static str;

	fn try_from(url: &Url) -> Result<Self, Self::Error> {
		Self::try_from(url.resource.as_str())
	}
}

fn serve(source: &StreamingSource, url: &str) -> bool {
	match *source {
		StreamingSource::Bandcamp => bandcamp::is_track(url),
		StreamingSource::SoundCloud | StreamingSource::YouTube | StreamingSource::YouTubeMusic => {
			url.starts_with(source.base_url().as_str())
		}
	}
}
