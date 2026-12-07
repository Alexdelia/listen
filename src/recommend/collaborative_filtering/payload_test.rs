use crate::recommend::collaborative_filtering::payload::{Page, page};

const BODY: &str = r#"{
		"payload": {
			"count": 2,
			"entity": "recording",
			"last_updated": 1769000000,
			"mbids": [
				{
					"latest_listened_at": "2026-07-01T10:00:00+00:00",
					"recording_mbid": "5ecaf4e8-c19d-4756-b697-20b8478b0c8c",
					"score": 8.5
				},
				{
					"latest_listened_at": null,
					"recording_mbid": "aaaaaaaa-c19d-4756-b697-20b8478b0c8c",
					"score": 7.25
				}
			],
			"model_id": "model",
			"model_url": "https://example.org",
			"offset": 50,
			"total_mbid_count": 1234,
			"user_id": "rob"
		}
	}"#;

fn positions(page: &Page) -> Vec<usize> {
	page.recommendation
		.iter()
		.map(|recommendation| recommendation.origin.position())
		.collect()
}

#[test]
fn the_offset_carries_over_into_the_position() {
	let page = page(BODY, 50);

	assert_eq!(positions(&page.unwrap()), vec![50, 51]);
}

#[test]
fn a_body_that_is_not_json_is_an_error() {
	assert_eq!(
		page("not json", 0).err().map(|error| error.to_string()),
		Some("failed to parse recommendation".to_owned())
	);
}

#[test]
fn the_count_and_the_total_come_from_the_payload() {
	let page = page(BODY, 0).unwrap();

	assert_eq!(page.fetched, 2);
	assert_eq!(page.total, 1234);
}

#[test]
fn every_recording_keeps_its_score_and_last_listen() {
	let page = page(BODY, 0).unwrap();
	let origin = |position: usize| {
		serde_json::to_value(&page.recommendation[position].origin)
			.unwrap()
			.get("collaborative_filtering")
			.cloned()
			.unwrap_or_default()
	};

	assert_eq!(origin(0)["score"], 8.5_f32);
	assert_eq!(origin(0)["latest_listened_at"], "2026-07-01T10:00:00Z");
	assert_eq!(origin(1)["score"], 7.25_f32);
	assert!(origin(1)["latest_listened_at"].is_null());
}

#[test]
fn a_last_listen_in_any_shape_listenbrainz_sends_is_written_in_utc_at_its_precision() {
	for (sent, written) in [
		("2026-07-01T10:00:00+00:00", "2026-07-01T10:00:00Z"),
		("2026-07-01T10:00:00Z", "2026-07-01T10:00:00Z"),
		(
			"2026-07-01T10:00:00.123456+00:00",
			"2026-07-01T10:00:00.123456Z",
		),
		(
			"2026-07-01T10:00:00.120000+00:00",
			"2026-07-01T10:00:00.120Z",
		),
		("2026-07-01T12:00:00.5+02:00", "2026-07-01T10:00:00.500Z"),
	] {
		let body = format!(
			r#"{{"payload": {{"count": 1, "total_mbid_count": 1, "mbids": [{{"latest_listened_at": "{sent}", "recording_mbid": "5ecaf4e8-c19d-4756-b697-20b8478b0c8c", "score": 1.0}}]}}}}"#
		);
		let page = page(&body, 0).unwrap();

		let value = serde_json::to_value(&page.recommendation[0].origin).unwrap();

		assert_eq!(
			value["collaborative_filtering"]["latest_listened_at"], written,
			"{sent}"
		);
	}
}
