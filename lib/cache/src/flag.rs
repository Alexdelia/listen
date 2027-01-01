use std::env;

const FALSE: [&str; 4] = ["0", "false", "no", "off"];

#[must_use = "reading the flag switches nothing, the caller decides on it"]
pub fn enabled(key: &str) -> bool {
	enabled_or(key, false)
}

#[must_use = "reading the flag switches nothing, the caller decides on it"]
pub fn enabled_or(key: &str, default: bool) -> bool {
	enabled_or_by(env::var(key).ok().as_deref(), default)
}

pub(super) fn enabled_or_by(value: Option<&str>, default: bool) -> bool {
	value
		.map(str::trim)
		.filter(|trimmed| !trimmed.is_empty())
		.map_or(default, |set| !FALSE.contains(&set.to_lowercase().as_str()))
}
