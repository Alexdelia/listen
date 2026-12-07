use listen_agent::{CLIENT, test_support::Answer};

use crate::{
	declaration::Source,
	endpoint::{Endpoint, test_support::Local},
	tag_suggestion::upvote::submit::{escaped, recording_list, submit, url},
};

fn source() -> Source {
	"7b5a3a8f-5e1d-4c43-9a1e-3f2d1c0b9a87"
		.parse()
		.expect("a valid mbid parses")
}

#[test]
fn the_real_tag_url_is_the_one_musicbrainz_serves() {
	assert_eq!(url(&Endpoint::real()), "https://musicbrainz.org/ws/2/tag");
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

#[test]
fn the_upvotes_go_to_the_tag_endpoint_under_the_bearer() {
	let local = Local::in_turn(vec![Answer::new(200, b"")]);

	submit(&local.remote(), "token", source(), &["vaporwave"]).expect("accepted");

	assert_eq!(
		local.server.path_list(),
		[format!("/ws/2/tag?client={CLIENT}")]
	);
	assert_eq!(local.server.received("authorization"), ["Bearer token"]);
	assert!(local.server.body_list()[0].contains("<name>vaporwave</name>"));
}
