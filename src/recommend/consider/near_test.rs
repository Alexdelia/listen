use crate::recommend::consider::near::near_line;

#[test]
fn a_forecast_recommendation_lists_what_it_is_near_with_their_q() {
	let near = near_line(vec![
		(
			"Mela! - \u{7dd1}\u{9ec4}\u{8272}\u{793e}\u{4f1a}".to_owned(),
			3,
		),
		("POP/STARS - K/DA".to_owned(), 0),
	]);

	assert!(near.contains("Mela!") && near.contains("q3"), "{near}");
	assert!(near.contains("POP/STARS") && near.contains("q0"), "{near}");
}

#[test]
fn nothing_near_adds_nothing() {
	assert_eq!(near_line(Vec::new()), "");
}
