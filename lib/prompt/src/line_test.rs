use crate::line::typed;

#[test]
fn a_typed_line_is_trimmed() {
	assert_eq!(typed("  abc123 \n"), Ok("abc123"));
}

#[test]
fn a_blank_line_is_refused() {
	assert!(typed("   ").is_err());
	assert!(typed("").is_err());
}
