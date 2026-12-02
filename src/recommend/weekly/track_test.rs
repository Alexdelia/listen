use crate::recommend::{
	recommendation::{Origin, Recommendation},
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
		found.iter().map(|r| r.mbid.to_string()).collect::<Vec<_>>(),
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
	assert!(found.iter().all(|r| matches!(
		r.origin,
		Origin::WeeklyExploration { week, .. } if week == date(2026, 7, 12)
	)));
}
