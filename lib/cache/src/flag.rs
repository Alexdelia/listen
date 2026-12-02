const FALSE: [&str; 4] = ["0", "false", "no", "off"];

#[must_use]
pub fn enabled(key: &str) -> bool {
	enabled_or(key, false)
}

#[must_use]
pub fn enabled_or(key: &str, default: bool) -> bool {
	enabled_or_by(std::env::var(key).ok().as_deref(), default)
}

pub(super) fn enabled_or_by(value: Option<&str>, default: bool) -> bool {
	value
		.map(str::trim)
		.filter(|value| !value.is_empty())
		.map_or(default, |value| {
			!FALSE.contains(&value.to_lowercase().as_str())
		})
}
