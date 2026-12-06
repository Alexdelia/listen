use crate::recommend::weekly::{
	exploration::explorations,
	test_support::{BARE_EXTENSION, CREATED_FOR, date},
};

#[test]
fn two_newest_weekly_explorations_newest_first() {
	let found = explorations(CREATED_FOR).unwrap_or_default();

	assert_eq!(
		found
			.iter()
			.map(|exploration| exploration.week)
			.collect::<Vec<_>>(),
		vec![date(2026, 7, 28), date(2026, 7, 12)]
	);
	assert_eq!(
		found
			.iter()
			.map(|exploration| exploration.mbid.to_string())
			.collect::<Vec<_>>(),
		vec![
			"66666666-6666-6666-6666-666666666666",
			"33333333-3333-3333-3333-333333333333"
		]
	);
}

#[test]
fn playlist_without_jspf_extension_does_not_abort_the_page() {
	let found = explorations(BARE_EXTENSION).unwrap_or_default();

	assert_eq!(
		found
			.iter()
			.map(|exploration| exploration.week)
			.collect::<Vec<_>>(),
		vec![date(2026, 7, 28)]
	);
}

#[test]
fn a_playlist_whose_identifier_holds_no_uuid_is_left_out() {
	let found = explorations(
		r#"{"playlists":[{"playlist":{
			"date": "2026-07-28T12:24:12.184152+00:00",
			"extension": {"https://musicbrainz.org/doc/jspf#playlist": {
				"additional_metadata": {"algorithm_metadata": {"source_patch": "weekly-exploration"}}
			}},
			"identifier": "https://listenbrainz.org/playlist/not-a-uuid"
		}}]}"#,
	)
	.unwrap_or_default();

	assert_eq!(found.len(), 0);
}

#[test]
fn a_page_that_is_not_json_is_an_error() {
	assert_eq!(
		explorations("not json")
			.err()
			.map(|error| error.to_string()),
		Some("failed to parse created for playlists".to_owned())
	);
}

#[test]
fn a_playlist_outside_the_listenbrainz_playlist_url_is_left_out() {
	let found = explorations(
		r#"{"playlists":[{"playlist":{
			"date": "2026-07-28T12:24:12.184152+00:00",
			"extension": {"https://musicbrainz.org/doc/jspf#playlist": {
				"additional_metadata": {"algorithm_metadata": {"source_patch": "weekly-exploration"}}
			}},
			"identifier": "https://example.org/66666666-6666-6666-6666-666666666666"
		}}]}"#,
	)
	.unwrap_or_default();

	assert_eq!(found.len(), 0);
}

#[test]
fn a_playlist_dated_in_any_offset_belongs_to_its_utc_week() {
	for (sent, week) in [
		("2026-07-28T12:24:12Z", date(2026, 7, 28)),
		("2026-07-28T12:24:12.184152+00:00", date(2026, 7, 28)),
		("2026-07-28T23:30:00-02:00", date(2026, 7, 29)),
		("2026-07-28T01:00:00+02:00", date(2026, 7, 27)),
	] {
		let body = format!(
			r#"{{"playlists":[{{"playlist":{{
				"date": "{sent}",
				"extension": {{"https://musicbrainz.org/doc/jspf#playlist": {{
					"additional_metadata": {{"algorithm_metadata": {{"source_patch": "weekly-exploration"}}}}
				}}}},
				"identifier": "https://listenbrainz.org/playlist/66666666-6666-6666-6666-666666666666"
			}}}}]}}"#
		);

		let found = explorations(&body).unwrap_or_default();

		assert_eq!(
			found
				.iter()
				.map(|exploration| exploration.week)
				.collect::<Vec<_>>(),
			vec![week],
			"{sent}"
		);
	}
}
