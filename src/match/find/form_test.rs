use async_std::task::block_on;
use listen_agent::test_support::Answer;
use musicbrainz_rs::entity::recording::Recording;
use serde_json::json;

use crate::r#match::{
	find::form::{accepted_title, artist, title},
	test_support::Bench,
};

fn recording(value: serde_json::Value) -> Recording {
	serde_json::from_value(value).expect("a recording")
}

fn credit(id: &str, name: &str) -> serde_json::Value {
	json!({"name": name, "artist": {"id": id, "name": name}})
}

#[test]
fn a_title_comes_with_its_aliases_each_after_its_romaji() {
	let aliased = recording(json!({
		"id": "r",
		"title": "Sakura",
		"aliases": [{"name": "\u{3055}\u{304f}\u{3089}"}, {"name": "Sakura"}],
	}));

	assert_eq!(
		title(&aliased, "Sakura"),
		["Sakura", "sakura", "\u{3055}\u{304f}\u{3089}"]
	);
}

#[test]
fn a_title_without_alias_is_alone() {
	assert_eq!(
		title(&recording(json!({"id": "r", "title": "t"})), "t"),
		["t"]
	);
}

#[test]
fn accepted_titles_are_normalized_once_each() {
	assert_eq!(
		accepted_title(&[
			"Bad Apple!!".to_owned(),
			"bad apple".to_owned(),
			"Night".to_owned()
		]),
		["badapple", "night"]
	);
}

#[test]
fn each_credited_artist_comes_with_the_aliases_musicbrainz_holds() {
	let bench = Bench::new(
		vec![
			Answer::new(
				200,
				br#"{"id":"a1","name":"Ateam","aliases":[{"name":"A-Team"}]}"#,
			),
			Answer::new(404, b"not found"),
		],
		Vec::new(),
	);
	let credited = recording(json!({
		"id": "r",
		"title": "t",
		"artist-credit": [credit("a1", "Ateam"), credit("a2", "nomico")],
	}));

	let form = block_on(artist(&bench.client, &credited));

	assert_eq!(form, [vec!["Ateam", "A-Team"], vec!["nomico"]]);
	assert_eq!(bench.local.server.path_list().len(), 2);
	assert!(bench.local.server.path_list()[0].starts_with("/ws/2/artist/a1"));
}

#[test]
fn a_recording_without_credit_has_no_artist() {
	let bench = Bench::new(Vec::new(), Vec::new());

	assert_eq!(
		block_on(artist(
			&bench.client,
			&recording(json!({"id": "r", "title": "t"}))
		)),
		Vec::<Vec<String>>::new()
	);
}
