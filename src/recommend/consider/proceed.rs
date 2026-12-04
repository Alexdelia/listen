use std::{io::Write, ops::ControlFlow};

use console::Term;
use miette::IntoDiagnostic as _;

use crate::prompt;

pub(super) fn proceed(out: &mut dyn Write, term: &Term) -> miette::Result<ControlFlow<()>> {
	writeln!(out).into_diagnostic()?;

	prompt::confirm(term, "continue", true).map(|confirmed| {
		if confirmed {
			ControlFlow::Continue(())
		} else {
			ControlFlow::Break(())
		}
	})
}
