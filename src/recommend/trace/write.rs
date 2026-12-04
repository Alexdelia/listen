use std::io::Write;

use miette::IntoDiagnostic as _;

use super::Document;

pub(in crate::recommend) fn write(
	document: &Document<'_>,
	out: &mut dyn Write,
) -> miette::Result<()> {
	serde_json::to_string_pretty(document)
		.into_diagnostic()
		.map_or_else(Err, |text| writeln!(out, "{text}").into_diagnostic())
}
