use super::offer::refused;

#[test]
fn a_refused_offer_is_a_cancellation_that_says_why_a_dump_is_needed() {
	let error = refused();

	assert_eq!(error.to_string(), "cancelled");
	assert_eq!(
		error.help().map(|help| help.to_string()),
		Some(
			"the index is built from the dump, no dump means nothing to recommend from".to_owned()
		)
	);
}
