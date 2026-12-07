pub(crate) fn literal(text: &str) -> String {
	format!("'{}'", text.replace('\'', "''"))
}
