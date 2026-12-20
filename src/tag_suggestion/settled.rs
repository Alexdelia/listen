use std::io::Write;

use console::style;
use miette::IntoDiagnostic as _;

use crate::r#match::Pending;

use super::{output, warned::warned};

pub(super) enum Settled {
	Failed(miette::Report),
	Off,
	Unlinked,
}

impl Pending for Settled {
	fn attach(self: Box<Self>, out: &mut dyn Write, err: &mut dyn Write) -> miette::Result<()> {
		match *self {
			Self::Failed(failure) => warned(err, &failure),
			Self::Off => Ok(()),
			Self::Unlinked => writeln!(
				out,
				"{}  {}",
				style(&output::LABEL).bold(),
				style("no streaming url to listen to").dim()
			)
			.into_diagnostic(),
		}
	}
}
