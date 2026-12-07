use std::io::Write;

use console::style;
use miette::IntoDiagnostic as _;

pub(super) enum Outcome {
	Failed(miette::Report),
	NoLogin,
	Silent,
}

impl Outcome {
	pub(super) fn say(self, out: &mut dyn Write, err: &mut dyn Write) -> miette::Result<()> {
		match self {
			Self::Failed(failure) => {
				let shown = format!("{failure:?}");
				writeln!(err, "{}\n{shown}", style("upvote not submitted").yellow())
					.into_diagnostic()
			}
			Self::NoLogin => writeln!(
				out,
				"{}",
				style("upvote not submitted, no musicbrainz login").dim()
			)
			.into_diagnostic(),
			Self::Silent => Ok(()),
		}
	}
}
