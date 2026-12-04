use crate::recommend::{
	recommendation::Recommendation,
	weekly::{
		test_support::{PLAYLIST, date},
		track::tracks,
	},
};

fn position(recommendation: &Recommendation) -> usize {
	recommendation.origin.position()
}

#[test]
fn every_recording_mbid_in_playlist_order() {
	let found = tracks(PLAYLIST, date(2026, 7, 12)).unwrap_or_default();

	assert_eq!(
		found
			.iter()
			.map(|recommendation| recommendation.mbid.to_string())
			.collect::<Vec<_>>(),
		vec![
			"5ecaf4e8-c19d-4756-b697-20b8478b0c8c",
			"aaaaaaaa-c19d-4756-b697-20b8478b0c8c"
		]
	);
}

#[test]
fn a_track_without_recording_identifier_keeps_the_playlist_position() {
	let found = tracks(PLAYLIST, date(2026, 7, 12)).unwrap_or_default();

	assert_eq!(found.iter().map(position).collect::<Vec<_>>(), vec![0, 2]);
}

#[test]
fn every_track_carries_the_playlist_week() {
	let found = tracks(PLAYLIST, date(2026, 7, 12)).unwrap_or_default();

	assert_eq!(found.len(), 2);
	assert!(found.iter().all(|recommendation| {
		serde_json::to_value(&recommendation.origin).unwrap()["weekly_exploration"]["week"]
			== "2026-07-12"
	}));
}

#[test]
fn a_recording_identifier_holding_no_uuid_is_left_out() {
	let found = tracks(
		r#"{"playlist":{
			"date": "2026-07-12T12:24:12.184152+00:00",
			"extension": {},
			"identifier": "https://listenbrainz.org/playlist/33333333-3333-3333-3333-333333333333",
			"track": [{"identifier": ["https://musicbrainz.org/recording/not-a-uuid"]}]
		}}"#,
		date(2026, 7, 12),
	)
	.unwrap_or_default();

	assert_eq!(found.len(), 0);
}

#[test]
fn a_playlist_that_is_not_json_is_an_error() {
	assert_eq!(
		tracks("not json", date(2026, 7, 12))
			.err()
			.map(|error| error.to_string()),
		Some("failed to parse playlist".to_owned())
	);
}
