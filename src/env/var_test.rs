use super::Var;

pub(super) const ALL: [Var; 5] = [
	Var::ComputeTagSuggestion,
	Var::MusicBrainzClientId,
	Var::MusicBrainzClientSecret,
	Var::MusicBrainzRating,
	Var::SoundcloudClientId,
];

#[test]
fn every_var_has_its_own_key() {
	assert_eq!(
		ALL.map(Var::key),
		[
			"DECLARATIVE_LISTEN_COMPUTE_TAG_SUGGESTION",
			"MUSICBRAINZ_CLIENT_ID",
			"MUSICBRAINZ_CLIENT_SECRET",
			"DECLARATIVE_LISTEN_MUSICBRAINZ_RATING",
			"SOUNDCLOUD_CLIENT_ID",
		]
	);
}
