use std::fmt::Display;

use dialoguer::{Input, theme::ColorfulTheme};
use miette::{IntoDiagnostic, WrapErr, miette};

use crate::answer::report;

pub fn line(label: &str) -> miette::Result<String> {
	Input::<String>::with_theme(&ColorfulTheme::default())
		.with_prompt(label)
		.validate_with(|input: &String| typed(input).map(drop))
		.interact_text()
		.map(|input| input.trim().to_owned())
		.into_diagnostic()
		.wrap_err("cannot read stdin")
}

pub fn parsed<T: Display, E: Display>(
	label: &str,
	parse: impl Fn(&str) -> Result<T, E>,
) -> miette::Result<T> {
	let theme = ColorfulTheme::default();

	let input = Input::<String>::with_theme(&theme)
		.with_prompt(label)
		.allow_empty(true)
		.report(false)
		.validate_with(|input: &String| parse(input.trim()).map(drop).map_err(|e| e.to_string()))
		.interact_text()
		.into_diagnostic()
		.wrap_err("cannot read stdin")?;

	let value = parse(input.trim()).map_err(|e| miette!("{e}"))?;
	report(&theme, label, &value)?;

	Ok(value)
}

pub(super) fn typed(input: &str) -> Result<&str, &'static str> {
	let input = input.trim();
	if input.is_empty() {
		return Err("nothing typed");
	}

	Ok(input)
}
