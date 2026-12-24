use listen_agent::test_support::Answer;
use serde_json::{Value, json};

pub(in crate::r#match) const MBID: &str = "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd";
pub(in crate::r#match) const SOUNDCLOUD: &str = "https://soundcloud.com/ateam/bad-apple";
pub(in crate::r#match) const RECORDING_LINE: &str = "Bad Apple!! - ? 3:59\n";

pub(in crate::r#match) fn recording_with(relation: &[Value]) -> Answer {
	let body = json!({
		"id": MBID,
		"title": " Bad Apple!! ",
		"length": 239_400_u32,
		"relations": relation,
	});

	Answer::new(200, body.to_string().as_bytes())
}

pub(in crate::r#match) fn linked(url: &str) -> Value {
	json!({
		"type": "free streaming",
		"type-id": "00000000-0000-0000-0000-000000000000",
		"direction": "forward",
		"target-type": "url",
		"ended": false,
		"url": {"id": "11111111-1111-1111-1111-111111111111", "resource": url},
	})
}

pub(in crate::r#match) fn youtube_music(id: &str) -> Value {
	linked(&format!("https://music.youtube.com/watch?v={id}"))
}
