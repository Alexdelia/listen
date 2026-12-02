#[cfg(test)]
mod lib_test;

use std::fmt::Display;

use console::{Key, Style, StyledObject, Term, strip_ansi_codes, style};
use dialoguer::{Confirm, Input, MultiSelect, theme::ColorfulTheme};
use miette::{IntoDiagnostic, WrapErr, bail, miette};

pub const YES: Style = Style::new().for_stderr().green();
pub const NO: Style = Style::new().for_stderr().red();

pub struct Choice {
	pub key: char,
	pub label: Option<&'static str>,
	pub style: Style,
	pub either_case: bool,
}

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

fn report(theme: &ColorfulTheme, label: &str, value: &impl Display) -> miette::Result<()> {
	Term::stderr()
		.write_line(&answered(theme, label, value))
		.into_diagnostic()
		.wrap_err("cannot write stderr")
}

fn answered(theme: &ColorfulTheme, label: &str, value: &impl Display) -> String {
	format!(
		"{} {} {} {value}",
		theme.success_prefix,
		theme.prompt_style.apply_to(label),
		theme.success_suffix
	)
}

#[must_use]
pub fn said(yes: bool) -> StyledObject<&'static str> {
	if yes {
		YES.apply_to("yes")
	} else {
		NO.apply_to("no")
	}
}

fn typed(input: &str) -> Result<&str, &'static str> {
	let input = input.trim();
	if input.is_empty() {
		return Err("nothing typed");
	}

	Ok(input)
}

pub fn confirm(asked: &str, default: bool) -> miette::Result<bool> {
	let theme = ColorfulTheme::default();

	let confirmed = Confirm::with_theme(&theme)
		.with_prompt(asked)
		.default(default)
		.report(false)
		.interact()
		.into_diagnostic()
		.wrap_err("cannot read stdin")?;
	report(&theme, asked, &said(confirmed))?;

	Ok(confirmed)
}

#[must_use]
pub fn interactive() -> bool {
	Term::stderr().is_term()
}

pub fn check(asked: &str, items: &[String]) -> miette::Result<Vec<usize>> {
	checked(&Term::stderr(), asked, items)
}

fn checked(term: &Term, asked: &str, items: &[String]) -> miette::Result<Vec<usize>> {
	if !term.is_term() {
		bail!(
			help = "run it from a terminal, stderr is where the question is put",
			"no terminal to read {asked} from"
		);
	}

	MultiSelect::with_theme(&ColorfulTheme::default())
		.with_prompt(asked)
		.items(items.iter().map(|item| strip_ansi_codes(item)))
		.report(false)
		.interact_on_opt(term)
		.map(Option::unwrap_or_default)
		.into_diagnostic()
		.wrap_err("cannot read stdin")
}

pub fn press(asked: &str, choices: &[Choice], on_enter: char) -> miette::Result<char> {
	pressed(&Term::stderr(), asked, choices, on_enter)
}

fn pressed(term: &Term, asked: &str, choices: &[Choice], on_enter: char) -> miette::Result<char> {
	if !term.is_term() {
		bail!(
			help = "run it from a terminal, stderr is where the question is put",
			"no terminal to read {asked} from"
		);
	}

	loop {
		term.write_str(&question(asked, choices))
			.into_diagnostic()
			.wrap_err("cannot write stderr")?;

		let pressed = term
			.read_key()
			.into_diagnostic()
			.wrap_err("cannot read stdin")?;

		let chosen = resolve(choices, on_enter, &pressed);
		let said = chosen.map_or_else(|| waiting(choices, &pressed), |key| key.to_string());
		term.write_line(&said)
			.into_diagnostic()
			.wrap_err("cannot write stderr")?;

		if let Some(key) = chosen {
			return Ok(key);
		}
	}
}

fn resolve(choices: &[Choice], on_enter: char, pressed: &Key) -> Option<char> {
	match pressed {
		Key::Enter => Some(on_enter),
		Key::Char(pressed) => choices
			.iter()
			.find(|choice| {
				choice.key == *pressed
					|| (choice.either_case && choice.key.eq_ignore_ascii_case(pressed))
			})
			.map(|choice| choice.key),
		_ => None,
	}
}

fn question(asked: &str, choices: &[Choice]) -> String {
	let keys = choices
		.iter()
		.map(|choice| choice.style.apply_to(choice.key).to_string())
		.collect::<Vec<_>>()
		.join("/");

	let theme = ColorfulTheme::default();

	format!(
		"{} {} [{keys}] ",
		theme.prompt_prefix,
		theme.prompt_style.apply_to(asked)
	)
}

fn waiting(choices: &[Choice], pressed: &Key) -> String {
	let expected = choices
		.iter()
		.map(|choice| {
			let key = choice.style.apply_to(choice.key);
			choice
				.label
				.map_or_else(|| key.to_string(), |label| format!("{key} ({label})"))
		})
		.collect::<Vec<_>>()
		.join(", ");
	let pressed = match pressed {
		Key::Char(pressed) => pressed.to_string(),
		other => format!("{other:?}"),
	};

	format!("waiting for {expected}, not '{}'", style(pressed).bold())
}
