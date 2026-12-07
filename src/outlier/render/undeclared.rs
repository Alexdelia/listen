use std::{io::Write, path::Path};

use console::style;
use miette::IntoDiagnostic as _;

use crate::{library, outlier::analyze::Undeclared, outlier::cache};

use super::listing::listed;

pub(super) const CAP: usize = 50;

pub(in crate::outlier) fn undeclared(
	out: &mut dyn Write,
	err: &mut dyn Write,
	cache: &Path,
	undeclared_list: &[Undeclared],
	username: &str,
) -> miette::Result<()> {
	writeln!(
		out,
		"\n{} {}",
		style(&undeclared_list.len()).bold().magenta(),
		style("listen not in file").magenta()
	)
	.into_diagnostic()?;

	if undeclared_list.is_empty() {
		writeln!(out, "none").into_diagnostic()?;
	}

	for each in undeclared_list.iter().take(CAP) {
		undeclared_line(out, each)?;
	}

	let more = more(undeclared_list);

	if more > 0 {
		writeln!(out, "{}", style(format!("+{more} more")).dim()).into_diagnostic()?;
	}

	kept(out, err, cache, undeclared_list, username, more > 0)
}

pub(super) const fn more(undeclared_list: &[Undeclared]) -> usize {
	undeclared_list.len().saturating_sub(CAP)
}

fn kept(
	out: &mut dyn Write,
	err: &mut dyn Write,
	cache: &Path,
	undeclared_list: &[Undeclared],
	username: &str,
	tell: bool,
) -> miette::Result<()> {
	match listed(undeclared_list)
		.and_then(|content| cache::undeclared::write(cache, username, &content))
	{
		Ok(path) if tell => {
			writeln!(out, "{}", style(&path.display()).bold().cyan()).into_diagnostic()
		}
		Ok(_) => Ok(()),
		Err(failure) => {
			let shown = format!("{failure:?}");

			writeln!(err, "{shown}").into_diagnostic()
		}
	}
}

fn undeclared_line(out: &mut dyn Write, undeclared: &Undeclared) -> miette::Result<()> {
	writeln!(
		out,
		"{:>4} {} {label}",
		style(&undeclared.listen).bold(),
		style(&undeclared.mbid).dim(),
		label = library::tag::join(&undeclared.track, &undeclared.artist)
	)
	.into_diagnostic()
}
