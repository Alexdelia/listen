use listen_agent::test_support::Answer;
use musicbrainz_rs::entity::recording::Recording;
use serde_json::json;

pub(in crate::tag_suggestion) const MBID: &str = "6a04afe4-cf2f-4052-a1e5-b6eea14eaefd";
pub(in crate::tag_suggestion) const SONG: &str = "https://music.youtube.com/watch?v=song";
const STYLE: [&str; 9] = [
	"Vaporwave",
	"Synthwave",
	"Ambient",
	"House",
	"Techno",
	"Trance",
	"Downtempo",
	"Electro",
	"Breakbeat",
];

pub(in crate::tag_suggestion) fn recording(id: &str) -> Recording {
	serde_json::from_value(json!({
		"id": id,
		"title": "Bad Apple!!",
		"genres": [{"name": "Vaporwave"}],
		"tags": [{"name": " City Pop ", "count": 1}],
	}))
	.expect("a recording parses")
}

pub(in crate::tag_suggestion) fn scores() -> Vec<u8> {
	let scored = STYLE
		.iter()
		.zip(1_u8..)
		.map(|(style, rank)| {
			(
				format!("Electronic---{style}"),
				json!(1.0_f64 - f64::from(rank) / 20.0_f64),
			)
		})
		.collect::<serde_json::Map<_, _>>();

	serde_json::to_vec(&scored).expect("the scores serialize")
}

pub(in crate::tag_suggestion) fn vocabulary() -> Answer {
	let listed = STYLE.join("\n");

	Answer::new(200, listed.as_bytes())
}
