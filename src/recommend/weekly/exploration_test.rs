use crate::recommend::weekly::{
	exploration::explorations,
	test_support::{BARE_EXTENSION, CREATED_FOR, date},
};

#[test]
fn two_newest_weekly_explorations_newest_first() {
	let found = explorations(CREATED_FOR).unwrap_or_default();

	assert_eq!(
		found.iter().map(|e| e.week).collect::<Vec<_>>(),
		vec![date(2026, 7, 28), date(2026, 7, 12)]
	);
	assert_eq!(
		found.iter().map(|e| e.mbid.to_string()).collect::<Vec<_>>(),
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
		found.iter().map(|e| e.week).collect::<Vec<_>>(),
		vec![date(2026, 7, 28)]
	);
}
