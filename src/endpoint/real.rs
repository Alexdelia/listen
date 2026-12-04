use super::Endpoint;

impl Endpoint {
	pub(crate) fn real() -> Self {
		Self {
			listenbrainz_api: String::from("https://api.listenbrainz.org/1"),
			musicbrainz_authority: String::from("musicbrainz.org"),
			musicbrainz_https: true,
			musicbrainz_web: String::from("https://musicbrainz.org"),
		}
	}
}
