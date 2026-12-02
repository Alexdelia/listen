use std::fmt::Display;

use console::Term;
use dialoguer::theme::ColorfulTheme;
use miette::{IntoDiagnostic, WrapErr};

pub(super) fn report(
	theme: &ColorfulTheme,
	label: &str,
	value: &impl Display,
) -> miette::Result<()> {
	Term::stderr()
		.write_line(&answered(theme, label, value))
		.into_diagnostic()
		.wrap_err("cannot write stderr")
}

pub(super) fn answered(theme: &ColorfulTheme, label: &str, value: &impl Display) -> String {
	format!(
		"{} {} {} {value}",
		theme.success_prefix,
		theme.prompt_style.apply_to(label),
		theme.success_suffix
	)
}
