use crate::{
	declaration::Source,
	tag_suggestion::upvote::submit::{escaped, recording_list},
};

fn source() -> Source {
	"7b5a3a8f-5e1d-4c43-9a1e-3f2d1c0b9a87"
		.parse()
		.expect("a valid mbid parses")
}

#[test]
fn every_checked_genre_is_sent_as_its_own_upvote_on_the_recording() {
	let body = recording_list(source(), &["vaporwave", "future funk"]);

	assert!(body.contains("<recording id=\"7b5a3a8f-5e1d-4c43-9a1e-3f2d1c0b9a87\">"));
	assert!(body.contains("<user-tag vote=\"upvote\"><name>vaporwave</name></user-tag>"));
	assert!(body.contains("<user-tag vote=\"upvote\"><name>future funk</name></user-tag>"));
	assert!(!body.contains("downvote"));
}

#[test]
fn a_genre_name_carrying_markup_is_escaped_rather_than_breaking_the_xml() {
	assert_eq!(escaped("r&b"), "r&amp;b");
	assert_eq!(escaped("<\"'>"), "&lt;&quot;&apos;&gt;");
}
