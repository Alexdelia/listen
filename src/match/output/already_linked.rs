use std::io::Write;

use console::style;
use miette::IntoDiagnostic as _;

pub(in crate::r#match) fn already_linked(out: &mut dyn Write, service: &str) -> miette::Result<()> {
	writeln!(out, "{} link already on musicbrainz", style(service).bold()).into_diagnostic()
}
