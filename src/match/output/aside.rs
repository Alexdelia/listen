use console::style;

pub(super) fn aside(text: Option<&str>) -> String {
	text.map(str::trim)
		.filter(|trimmed| !trimmed.is_empty())
		.map_or_else(String::default, |shown| {
			format!(" {}", style(format!("({shown})")).dim())
		})
}
