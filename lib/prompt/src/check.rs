use console::{Term, strip_ansi_codes};
use dialoguer::{MultiSelect, theme::ColorfulTheme};
use miette::{IntoDiagnostic, WrapErr, bail};

pub fn check(asked: &str, items: &[String]) -> miette::Result<Vec<usize>> {
	checked(&Term::stderr(), asked, items)
}

pub(super) fn checked(term: &Term, asked: &str, items: &[String]) -> miette::Result<Vec<usize>> {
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
