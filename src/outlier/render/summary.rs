use std::io::Write;

use console::style;
use miette::IntoDiagnostic as _;

use crate::{format, outlier::analyze::Analysis};

pub(in crate::outlier) fn matched(out: &mut dyn Write, analysis: &Analysis) -> miette::Result<()> {
	writeln!(
		out,
		"{} {matched}/{declared} declared recording",
		style("matched").bold().magenta(),
		matched = analysis.matched,
		declared = analysis.declared
	)
	.into_diagnostic()
}

pub(in crate::outlier) fn median(out: &mut dyn Write, analysis: &Analysis) -> miette::Result<()> {
	writeln!(
		out,
		"\n{} {}",
		style("median listen/day per q").bold().magenta(),
		style("(declared)").dim()
	)
	.into_diagnostic()?;

	for (quality, count) in &analysis.declared_per_q {
		let color = format::q_style(*quality);
		let percent = count
			.saturating_mul(100)
			.div_euclid(analysis.declared.max(1));

		let head = format!("{}:", color.clone().bold().apply_to(format!("q{quality}")));
		let tail = style(format!("{count:>4}{percent:>3}%")).dim().to_string();
		let median = analysis
			.median
			.get(quality)
			.map_or_else(String::new, |median| {
				format!(" {:.4}", color.apply_to(median))
			});

		writeln!(out, "{head}{median} {tail}").into_diagnostic()?;
	}

	Ok(())
}
