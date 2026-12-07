use console::strip_ansi_codes;
use musicbrainz_rs::entity::{alias::Alias, recording::Recording};
use serde_json::json;

use crate::{r#match::output::recording::recording, world::test_support::Refusing};

fn shown(json: serde_json::Value, title: &str) -> String {
	let mut out = Vec::new();
	let fetched: Recording = serde_json::from_value(json).expect("a recording");

	recording(&mut out, &fetched, title, 239).unwrap();

	strip_ansi_codes(&String::from_utf8(out).unwrap()).into_owned()
}

#[test]
fn a_recording_shows_title_credit_and_length() {
	assert_eq!(
		shown(
			json!({
				"id": "r",
				"title": "Bad Apple!!",
				"artist-credit": [{"name": "Alstroemeria Records", "joinphrase": " feat. ", "artist": {"id": "a", "name": "Alstroemeria Records"}}, {"name": "nomico", "artist": {"id": "n", "name": "nomico"}}],
			}),
			"Bad Apple!!"
		),
		"Bad Apple!! - Alstroemeria Records feat. nomico 3:59\n"
	);
}

#[test]
fn a_recording_shows_its_other_name_and_comment_aside() {
	let mut fetched: Recording = serde_json::from_value(
		json!({"id": "r", "title": "Bad Apple!!", "disambiguation": "remix"}),
	)
	.expect("a recording");
	fetched.aliases = Some(vec![Alias {
		name: "Bad Apple".to_owned(),
		primary: Some(true),
		..Alias::default()
	}]);
	let mut out = Vec::new();

	recording(&mut out, &fetched, "Bad Apple!!", 239).unwrap();

	assert_eq!(
		strip_ansi_codes(&String::from_utf8(out).unwrap()),
		"Bad Apple!! (Bad Apple) (remix) - ? 3:59\n"
	);
}

#[test]
fn a_refused_line_is_an_error() {
	let fetched: Recording =
		serde_json::from_value(json!({"id": "r", "title": "t"})).expect("a recording");

	assert_eq!(
		recording(&mut Refusing, &fetched, "t", 239)
			.unwrap_err()
			.to_string(),
		"refused"
	);
}
