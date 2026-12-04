use listen_agent::test_support::Answer;
use serde_json::json;

pub(in crate::recommend) const ARTIST: &str = "beff21d3-88c7-4ee0-8b7a-40b6db22c6d7";
pub(in crate::recommend) const FIRST: &str = "5ecaf4e8-c19d-4756-b697-20b8478b0c8c";
pub(in crate::recommend) const SECOND: &str = "aaaaaaaa-c19d-4756-b697-20b8478b0c8c";

pub(in crate::recommend) fn collaborative_filtering(mbid_list: &[&str]) -> Answer {
	let mbids: Vec<_> = mbid_list
		.iter()
		.map(|mbid| json!({"recording_mbid": mbid, "score": 1.5_f32, "latest_listened_at": null}))
		.collect();

	Answer::new(
		200,
		json!({"payload": {"count": mbids.len(), "total_mbid_count": mbids.len(), "mbids": mbids}})
			.to_string()
			.as_bytes(),
	)
}

pub(in crate::recommend) fn catalogue() -> Vec<Answer> {
	vec![
		Answer::new(
			200,
			json!({"id": ARTIST, "name": "Pendulum"})
				.to_string()
				.as_bytes(),
		),
		Answer::new(
			200,
			json!({
				"recording-count": 2_u64,
				"recording-offset": 0_u64,
				"recordings": [
					{"id": FIRST, "title": "a title", "first-release-date": "2008-05-09"},
					{"id": SECOND, "title": "a title", "first-release-date": "2010-05-24"},
				],
			})
			.to_string()
			.as_bytes(),
		),
	]
}

pub(in crate::recommend) fn popularity() -> Answer {
	Answer::new(
		200,
		json!([
			{"recording_mbid": FIRST, "total_listen_count": 100_u64, "total_user_count": 3_u64},
			{"recording_mbid": SECOND, "total_listen_count": 900_u64, "total_user_count": 4_u64},
		])
		.to_string()
		.as_bytes(),
	)
}
