use std::io::Write;

use console::style;
use miette::IntoDiagnostic as _;
use musicbrainz_rs::entity::recording::Recording;

use crate::r#match::Suggest;

use super::{run::run, suggester::Suggester};

impl Suggest for Suggester<'_> {
	fn suggest(
		&self,
		recording: &Recording,
		url: Option<&str>,
		out: &mut dyn Write,
		err: &mut dyn Write,
	) -> miette::Result<()> {
		if !self.enabled {
			return Ok(());
		}

		run(self, recording, url, out, err).or_else(|failure| warned(err, &failure))
	}
}

fn warned(err: &mut dyn Write, failure: &miette::Report) -> miette::Result<()> {
	let shown = format!("{failure:?}");

	writeln!(err, "{}\n{shown}", style("no tag suggestion").yellow()).into_diagnostic()
}
