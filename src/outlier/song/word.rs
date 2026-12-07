pub(super) fn normalize(text: &str) -> String {
	word(text).join(" ")
}

pub(super) fn word(text: &str) -> Vec<String> {
	text.to_lowercase()
		.split(|character: char| !character.is_alphanumeric())
		.filter(|part| !part.is_empty())
		.map(str::to_owned)
		.collect()
}
