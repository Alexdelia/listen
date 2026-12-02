use crate::r#match::output::aside::aside;

#[test]
fn an_aside_is_skipped_when_blank() {
	assert_eq!(aside(None), "");
	assert_eq!(aside(Some("  ")), "");
	assert!(aside(Some("live")).contains("(live)"));
}
