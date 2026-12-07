use std::io::Write;

use console::style;
use listen_process::Run;
use miette::IntoDiagnostic as _;

use crate::open;

use super::clipboard;

pub(in crate::r#match) fn musicbrainz(
	out: &mut dyn Write,
	run: &dyn Run,
	web: &str,
	mbid: &str,
	url: &str,
) -> miette::Result<()> {
	clipboard::copy(run, url)?;
	open::open(run, &format!("{web}/recording/{mbid}/edit"))?;

	writeln!(
		out,
		"{} add free streaming relationship (copied)",
		style("musicbrainz").bold()
	)
	.into_diagnostic()
}
