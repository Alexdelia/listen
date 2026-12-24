const UNRESERVED_SYMBOL: &[u8] = b"-_.~";

pub(super) fn percent_encode(text: &str) -> String {
	text.bytes().map(encoded).collect()
}

fn encoded(byte: u8) -> String {
	if byte.is_ascii_alphanumeric() || UNRESERVED_SYMBOL.contains(&byte) {
		char::from(byte).to_string()
	} else {
		format!("%{byte:02X}")
	}
}
