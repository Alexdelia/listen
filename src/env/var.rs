#[derive(Clone, Copy)]
pub(crate) enum Var {
	ComputeTagSuggestion,
	MusicBrainzClientId,
	MusicBrainzClientSecret,
	MusicBrainzRating,
	SoundcloudClientId,
}

impl Var {
	pub(crate) const fn key(self) -> &'static str {
		match self {
			Self::ComputeTagSuggestion => "DECLARATIVE_LISTEN_COMPUTE_TAG_SUGGESTION",
			Self::MusicBrainzClientId => "MUSICBRAINZ_CLIENT_ID",
			Self::MusicBrainzClientSecret => "MUSICBRAINZ_CLIENT_SECRET",
			Self::MusicBrainzRating => "DECLARATIVE_LISTEN_MUSICBRAINZ_RATING",
			Self::SoundcloudClientId => "SOUNDCLOUD_CLIENT_ID",
		}
	}
}
