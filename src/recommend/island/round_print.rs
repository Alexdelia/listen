use std::io::Write;

use console::style;
use miette::IntoDiagnostic as _;

use crate::format::genre_list;

use super::round::{Glance, Round};

pub(super) fn print(round: &[Round], out: &mut dyn Write) -> miette::Result<()> {
	for one in round {
		let barren: Vec<&Glance> = one
			.island
			.iter()
			.filter(|glance| glance.candidate == 0)
			.collect();

		say(&barren, out)?;

		if let Some(without) = one.next_without {
			again(without, out)?;
		}
	}

	Ok(())
}

fn say(barren: &[&Glance], out: &mut dyn Write) -> miette::Result<()> {
	let width = barren
		.iter()
		.map(|glance| genre_list::width(&glance.name))
		.max()
		.unwrap_or_default();

	for glance in barren {
		writeln!(
			out,
			"{name}{pad} {} {:>4} {} {:>4} {}",
			style("no candidate").yellow(),
			style(&glance.user).cyan(),
			style("user").dim().cyan(),
			style(&glance.seed).green(),
			style("seed").dim().green(),
			name = genre_list::text(&glance.name),
			pad = genre_list::pad(&glance.name, width)
		)
		.into_diagnostic()?;
	}

	Ok(())
}

fn again(seed: usize, out: &mut dyn Write) -> miette::Result<()> {
	writeln!(
		out,
		"{} {} {}\n",
		style("re-partitioning without").dim(),
		style(&seed).green(),
		style("seed").dim()
	)
	.into_diagnostic()
}
