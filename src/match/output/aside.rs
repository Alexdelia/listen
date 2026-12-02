use console::style;

pub(super) fn aside(s: Option<&str>) -> String {
	s.map(str::trim)
		.filter(|s| !s.is_empty())
		.map_or_else(String::default, |s| {
			format!(" {}", style(format!("({s})")).dim())
		})
}
