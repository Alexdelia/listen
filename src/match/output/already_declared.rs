use std::io::Write;

use console::style;
use miette::IntoDiagnostic as _;

use crate::{declaration::Quality, format};

pub(in crate::r#match) fn already_declared(
	out: &mut dyn Write,
	written: &str,
) -> miette::Result<()> {
	let shown = written.parse::<Quality>().map_or_else(
		|_| style(format!("q{written}")).dim().to_string(),
		|parsed| {
			format::q_style(parsed)
				.apply_to(format!("q{parsed}"))
				.to_string()
		},
	);

	writeln!(out, "{} {shown}", style("already declared").bold()).into_diagnostic()
}
