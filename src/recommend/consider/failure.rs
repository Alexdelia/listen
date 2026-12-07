use std::io::Write;

use miette::IntoDiagnostic as _;

pub(super) fn notice(err: &mut dyn Write, failure: &miette::Report) -> miette::Result<()> {
	let shown = format!("{failure:?}");

	writeln!(err, "{shown}").into_diagnostic()
}
