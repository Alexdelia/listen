use console::style;

pub(crate) const SEPARATOR: &str = " / ";

pub(crate) fn text(list: &str) -> String {
	list.split(SEPARATOR)
		.map(|genre| style(&genre).dim().white().to_string())
		.collect::<Vec<_>>()
		.join(&style(&SEPARATOR).dim().to_string())
}

pub(crate) fn width(list: &str) -> usize {
	list.chars().count()
}

pub(crate) fn pad(list: &str, width: usize) -> String {
	" ".repeat(width.saturating_sub(self::width(list)))
}
