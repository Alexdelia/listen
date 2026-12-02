use crate::recommend::target::{Target, known, parse};

#[test]
fn an_mbid_is_an_artist() {
	assert!(matches!(
		parse("beff21d3-88c7-4ee0-8b7a-40b6db22c6d7"),
		Target::Artist(mbid) if mbid.to_string() == "beff21d3-88c7-4ee0-8b7a-40b6db22c6d7"
	));
}

#[test]
fn anything_else_is_a_username() {
	assert!(matches!(
		parse("alexdelia"),
		Target::Username(username) if username == "alexdelia"
	));
}

#[test]
fn a_truncated_mbid_is_not_an_artist() {
	assert!(matches!(parse("beff21d3-88c7"), Target::Username(_)));
}

#[test]
fn a_known_artist_target_needs_no_cache() {
	assert!(matches!(
		known(Some("beff21d3-88c7-4ee0-8b7a-40b6db22c6d7")),
		Ok(Target::Artist(_))
	));
}

#[test]
fn a_known_username_is_taken_as_given() {
	assert!(matches!(
		known(Some("alexdelia")),
		Ok(Target::Username(username)) if username == "alexdelia"
	));
}
