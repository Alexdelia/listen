use musicbrainz_rs::entity::artist_credit::ArtistCredit;

use super::unknown::UNKNOWN;

pub(super) fn credit_line(credit: Option<&[ArtistCredit]>) -> String {
	let mut out = String::new();

	for c in credit.into_iter().flatten() {
		out.push_str(&c.name);
		out.push_str(c.joinphrase.as_deref().unwrap_or_default());
	}

	let out = out.trim();

	if out.is_empty() {
		UNKNOWN.to_string()
	} else {
		out.to_string()
	}
}
