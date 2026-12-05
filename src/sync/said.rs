use std::io::Write;

use miette::IntoDiagnostic as _;

pub(super) fn said(error_list: &[miette::Report], err: &mut dyn Write) -> miette::Result<()> {
	if error_list.is_empty() {
		return Ok(());
	}

	write!(err, "\n\nerrors:\n\n").into_diagnostic()?;
	for error in error_list {
		let shown = format!("{error:?}");
		writeln!(err, "{shown}").into_diagnostic()?;
	}

	Ok(())
}
