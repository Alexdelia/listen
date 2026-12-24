use crate::r#match::percent_encode::percent_encode;

#[test]
fn letters_digits_and_unreserved_symbols_go_out_as_written() {
	assert_eq!(percent_encode("aZ09-_.~"), "aZ09-_.~");
}

#[test]
fn everything_else_goes_out_as_its_utf8_bytes() {
	assert_eq!(percent_encode("a b&c#\u{e9}"), "a%20b%26c%23%C3%A9");
}

#[test]
fn a_percent_sign_is_encoded_again() {
	assert_eq!(percent_encode("%3D"), "%253D");
}
