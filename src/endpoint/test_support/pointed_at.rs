use crate::endpoint::Endpoint;

impl Endpoint {
	pub(crate) fn pointed_at(origin: &str) -> Self {
		Self {
			hugging_face: origin.to_owned(),
			listenbrainz_api: format!("{origin}/1"),
			musicbrainz_authority: origin.trim_start_matches("http://").to_owned(),
			musicbrainz_https: false,
			musicbrainz_web: origin.to_owned(),
			youtube_music: origin.to_owned(),
		}
	}
}
