use std::io::Write;

use console::style;
use listen_process::Run;
use miette::IntoDiagnostic as _;

use crate::open;

use super::edit_page::edit_page;

pub(in crate::r#match) fn musicbrainz(
	out: &mut dyn Write,
	run: &dyn Run,
	web: &str,
	mbid: &str,
	url: &str,
) -> miette::Result<()> {
	open::open(run, &edit_page(web, mbid, url))?;

	writeln!(
		out,
		"{musicbrainz} add free streaming relationship (pre-filled)",
		musicbrainz = style("musicbrainz").bold()
	)
	.into_diagnostic()
}
