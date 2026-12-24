use listen_agent::test_support::Answer;
use serde_json::json;

use crate::r#match::test_support::{
	Bench, MBID, SOUNDCLOUD, linked, play, recording_with, refused_on,
};

#[test]
fn a_recording_without_a_title_is_an_error() {
	let body = json!({"id": MBID, "title": "  ", "length": 239_000_u32});
	let bench = Bench::new(
		vec![Answer::new(200, body.to_string().as_bytes())],
		Vec::new(),
	);

	let played = play("untitled", &bench, "", false);

	assert_eq!(
		played.declared.unwrap_err().to_string(),
		format!("recording {MBID} has no title")
	);
	assert_eq!(played.out, "");
}

#[test]
fn a_recording_without_a_length_is_an_error() {
	let body = json!({"id": MBID, "title": "Bad Apple!!"});
	let bench = Bench::new(
		vec![Answer::new(200, body.to_string().as_bytes())],
		Vec::new(),
	);

	let played = play("lengthless", &bench, "", false);

	assert_eq!(
		played.declared.unwrap_err().to_string(),
		"recording Bad Apple!! has no length, cannot confirm match by duration"
	);
}

#[test]
fn a_recording_musicbrainz_refuses_is_an_error() {
	let bench = Bench::new(vec![Answer::new(404, b"{}")], Vec::new());

	let played = play("unfetched", &bench, "", false);

	assert!(
		played
			.declared
			.unwrap_err()
			.to_string()
			.starts_with(&format!("failed to fetch recording {MBID}\n"))
	);
	assert_eq!(played.out, "");
}

#[test]
fn a_recording_line_refused_is_an_error() {
	let bench = Bench::new(vec![recording_with(&[linked(SOUNDCLOUD)])], Vec::new());

	assert_eq!(refused_on("Bad Apple", &bench, ""), "refused");
}
