use dialoguer::{Confirm, theme::ColorfulTheme};
use miette::{IntoDiagnostic, WrapErr};

use crate::{answer::report, yes_no::said};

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
