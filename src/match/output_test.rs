use musicbrainz_rs::entity::{artist::Artist, artist_credit::ArtistCredit};

use crate::r#match::output::{UNKNOWN, aside, credit_line};

#[test]
fn an_aside_is_skipped_when_blank() {
	assert_eq!(aside(None), "");
	assert_eq!(aside(Some("  ")), "");
	assert!(aside(Some("live")).contains("(live)"));
}

#[test]
fn a_credit_joins_every_artist_with_its_join_phrase() {
	let credit = |name: &str, joinphrase: &str| ArtistCredit {
		name: name.to_string(),
		joinphrase: Some(joinphrase.to_string()),
		artist: Artist::default(),
	};

	assert_eq!(
		credit_line(Some(&[credit("Kessoku Band", " feat. "), credit("Ao", "")])),
		"Kessoku Band feat. Ao"
	);
	assert_eq!(credit_line(None), UNKNOWN);
}
