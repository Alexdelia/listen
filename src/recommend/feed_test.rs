use crate::recommend::feed::Report;

#[test]
fn a_remote_report_serializes_under_its_source_name() {
	let value = serde_json::to_value(Report::CollaborativeFiltering {
		username: "alexdelia".to_string(),
	})
	.unwrap_or_default();

	assert_eq!(value["collaborative_filtering"]["username"], "alexdelia");
}
