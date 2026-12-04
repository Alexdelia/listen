use musicbrainz_rs::entity::recording::Recording;
use serde_json::{Value, json};

use crate::streaming_source::streaming_url;

fn url_relation(kind: &str, ended: Option<bool>, resource: &str) -> Value {
	json!({
		"type": kind,
		"type-id": "id",
		"direction": "forward",
		"ended": ended,
		"url": {"id": "u", "resource": resource},
	})
}

fn area_relation(kind: &str) -> Value {
	json!({
		"type": kind,
		"type-id": "id",
		"direction": "forward",
		"area": {},
	})
}

fn recording(relation_list: &Value) -> Recording {
	serde_json::from_value(json!({
		"id": "r",
		"title": "t",
		"relations": relation_list,
	}))
	.expect("a recording is parsed")
}

#[test]
fn the_streaming_urls_of_a_recording_are_its_free_and_plain_streaming_relations() {
	let recording = recording(&json!([
		url_relation("free streaming", None, "https://a.test/free"),
		url_relation("streaming", Some(false), "https://a.test/plain"),
	]));

	assert_eq!(
		streaming_url(&recording).collect::<Vec<_>>(),
		["https://a.test/free", "https://a.test/plain"]
	);
}

#[test]
fn a_streaming_relation_that_ended_is_no_longer_a_streaming_url() {
	let recording = recording(&json!([url_relation(
		"streaming",
		Some(true),
		"https://a.test/gone"
	)]));

	assert_eq!(streaming_url(&recording).count(), 0);
}

#[test]
fn a_relation_that_is_no_streaming_is_not_a_streaming_url() {
	let recording = recording(&json!([url_relation(
		"purchase for download",
		None,
		"https://a.test/buy"
	)]));

	assert_eq!(streaming_url(&recording).count(), 0);
}

#[test]
fn a_streaming_relation_to_anything_but_a_url_is_not_a_streaming_url() {
	let recording = recording(&json!([area_relation("streaming")]));

	assert_eq!(streaming_url(&recording).count(), 0);
}

#[test]
fn a_recording_with_no_relation_has_no_streaming_url() {
	assert_eq!(streaming_url(&recording(&Value::Null)).count(), 0);
}
