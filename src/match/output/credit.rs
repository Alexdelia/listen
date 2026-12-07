use musicbrainz_rs::entity::artist_credit::ArtistCredit;

use super::unknown::UNKNOWN;

pub(super) fn credit_line(credit: Option<&[ArtistCredit]>) -> String {
	let mut joined = String::new();

	for artist in credit.into_iter().flatten() {
		joined.push_str(&artist.name);
		joined.push_str(artist.joinphrase.as_deref().unwrap_or_default());
	}

	let trimmed = joined.trim();

	if trimmed.is_empty() {
		UNKNOWN.to_owned()
	} else {
		trimmed.to_owned()
	}
}
