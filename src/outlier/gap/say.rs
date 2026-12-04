use std::io::Write;

use console::style;
use listen_index::own::Gap;
use miette::IntoDiagnostic as _;

pub(super) struct Hole<'gap> {
	pub day: u64,
	pub gap: &'gap Gap,
}

pub(super) fn holed(out: &mut dyn Write, hole: &[Hole<'_>]) -> miette::Result<()> {
	if hole.is_empty() {
		return Ok(());
	}

	writeln!(
		out,
		"{}{}{}{}",
		style(&hole.len()).bold().yellow(),
		style(" window no dump covered, ").yellow(),
		style(&hole.iter().map(|each| each.day).sum::<u64>())
			.bold()
			.yellow(),
		style(" day of listens out of the counts").yellow()
	)
	.into_diagnostic()?;

	for each in hole {
		writeln!(
			out,
			"{} {} {}",
			style(&each.gap.from).dim(),
			style("to").yellow(),
			style(format!(
				"{to} ({day} day)",
				to = each.gap.to,
				day = each.day
			))
			.dim()
		)
		.into_diagnostic()?;
	}

	Ok(())
}

pub(super) fn unreadable(err: &mut dyn Write, gap: &Gap) -> miette::Result<()> {
	writeln!(
		err,
		"{}{}{}{}{}",
		style("cannot read the window ").yellow(),
		style(&gap.from).bold().yellow(),
		style(" to ").yellow(),
		style(&gap.to).bold().yellow(),
		style(", the days it holds are counted as covered").yellow()
	)
	.into_diagnostic()
}
