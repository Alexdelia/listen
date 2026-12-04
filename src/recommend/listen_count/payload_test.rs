use crate::recommend::listen_count::payload::popularity;

const BODY: &str = r#"[
		{
			"recording_mbid": "5ecaf4e8-c19d-4756-b697-20b8478b0c8c",
			"total_listen_count": 12791,
			"total_user_count": 1492
		},
		{
			"recording_mbid": "aaaaaaaa-c19d-4756-b697-20b8478b0c8c",
			"total_listen_count": null,
			"total_user_count": null
		}
	]"#;

#[test]
fn every_recording_keeps_its_counts() {
	let found = popularity(BODY).unwrap_or_default();

	assert_eq!(
		found
			.iter()
			.map(|entry| (entry.total_listen_count, entry.total_user_count))
			.collect::<Vec<_>>(),
		vec![(Some(12791), Some(1492)), (None, None)]
	);
}

#[test]
fn a_broken_body_is_an_error() {
	assert!(popularity("not json").is_err());
}
