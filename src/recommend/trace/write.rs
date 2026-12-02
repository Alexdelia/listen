use std::io::{self, Write};

use miette::IntoDiagnostic;

use super::Document;

pub(in crate::recommend) fn write(document: &Document<'_>) -> miette::Result<()> {
	let mut stdout = io::stdout().lock();
	serde_json::to_writer_pretty(&mut stdout, document).into_diagnostic()?;
	writeln!(stdout).into_diagnostic()?;

	Ok(())
}
