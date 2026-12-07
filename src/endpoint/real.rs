use super::Endpoint;
use crate::streaming_source::StreamingSource;

impl Endpoint {
	pub(crate) fn real() -> Self {
		Self {
			hugging_face: String::from("https://huggingface.co"),
			listenbrainz_api: String::from("https://api.listenbrainz.org/1"),
			musicbrainz_authority: String::from("musicbrainz.org"),
			musicbrainz_https: true,
			musicbrainz_web: String::from("https://musicbrainz.org"),
			youtube_music: StreamingSource::YouTubeMusic.base_url(),
		}
	}
}
