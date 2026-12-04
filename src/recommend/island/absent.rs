use std::io::Write;

use console::style;
use miette::IntoDiagnostic as _;

pub(in crate::recommend) fn absent(err: &mut dyn Write) -> miette::Result<()> {
	writeln!(
		err,
		"{}{}{}",
		style("no island index, ").dim(),
		style("run --source island").dim().green(),
		style(" to build it").dim()
	)
	.into_diagnostic()
}
