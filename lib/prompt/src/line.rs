use std::fmt::Display;

use console::Term;
use dialoguer::{Input, theme::ColorfulTheme};
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use crate::answer::report;

pub fn line(term: &Term, label: &str) -> miette::Result<String> {
	Input::<String>::with_theme(&ColorfulTheme::default())
		.with_prompt(label)
		.validate_with(|input: &String| typed(input).map(drop))
		.interact_text_on(term)
		.map(|input| input.trim().to_owned())
		.into_diagnostic()
		.wrap_err("cannot read stdin")
}

pub fn parsed<T, E, F>(term: &Term, label: &str, parse: F) -> miette::Result<T>
where
	T: Display,
	E: Display,
	F: Fn(&str) -> Result<T, E>,
{
	let theme = ColorfulTheme::default();
	let mut last = Err(miette!("nothing typed"));

	let typed = Input::<String>::with_theme(&theme)
		.with_prompt(label)
		.allow_empty(true)
		.report(false)
		.validate_with(|input: &String| {
			last = parse(input.trim()).map_err(|error| miette!("{error}"));
			last.as_ref().map(drop).map_err(ToString::to_string)
		})
		.interact_text_on(term)
		.map(drop)
		.into_diagnostic()
		.wrap_err("cannot read stdin");
	let value = typed.and(last)?;

	report(term, &theme, label, &value).map(|()| value)
}

pub(super) fn typed(input: &str) -> Result<&str, &'static str> {
	let trimmed = input.trim();
	if trimmed.is_empty() {
		return Err("nothing typed");
	}

	Ok(trimmed)
}
