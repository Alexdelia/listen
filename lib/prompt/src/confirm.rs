use console::Term;
use dialoguer::{Confirm, theme::ColorfulTheme};
use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::{answer::report, yes_no::said};

pub fn confirm(term: &Term, asked: &str, default: bool) -> miette::Result<bool> {
	let theme = ColorfulTheme::default();

	let confirmed = Confirm::with_theme(&theme)
		.with_prompt(asked)
		.default(default)
		.report(false)
		.interact_on(term)
		.into_diagnostic()
		.wrap_err("cannot read stdin")?;

	report(term, &theme, asked, &said(confirmed)).map(|()| confirmed)
}
