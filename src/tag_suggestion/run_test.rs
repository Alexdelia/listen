use std::collections::HashSet;

use musicbrainz_rs::entity::recording::Recording;
use serde_json::json;

use crate::tag_suggestion::run::carried;

#[test]
fn the_genres_and_tags_a_recording_carries_are_read_trimmed_and_lowercased() {
	let recording: Recording = serde_json::from_value(json!({
		"id": "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd",
		"title": "Bad Apple!!",
		"genres": [{"name": "Vaporwave"}],
		"tags": [{"name": " City Pop "}],
	}))
	.unwrap();

	assert_eq!(
		carried(&recording),
		HashSet::from(["vaporwave".to_owned(), "city pop".to_owned()])
	);
}

#[test]
fn a_recording_carrying_nothing_carries_no_genre() {
	let recording: Recording = serde_json::from_value(json!({
		"id": "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd",
		"title": "Bad Apple!!",
	}))
	.unwrap();

	assert!(carried(&recording).is_empty());
}
