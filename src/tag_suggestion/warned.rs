use std::io::Write;

use console::style;
use miette::IntoDiagnostic as _;

pub(super) fn warned(err: &mut dyn Write, failure: &miette::Report) -> miette::Result<()> {
	let shown = format!("{failure:?}");

	writeln!(err, "{}\n{shown}", style("no tag suggestion").yellow()).into_diagnostic()
}
