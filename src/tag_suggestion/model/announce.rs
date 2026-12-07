use std::{io::Write, iter};

use console::style;
use miette::IntoDiagnostic as _;

use super::log::Log;

const NAMED: usize = 8;
const NCCL: &str = "nccl";

pub(super) fn announce(out: &mut dyn Write, planned: &Log) -> miette::Result<()> {
	writeln!(out, "{}", announcement(planned).join("\n")).into_diagnostic()
}

fn announcement(planned: &Log) -> Vec<String> {
	let planned_list = planned
		.build()
		.iter()
		.chain(planned.fetch())
		.collect::<Vec<_>>();
	let unnamed = planned_list.len().saturating_sub(NAMED);

	let header = format!(
		"{}{}{}{}{}",
		style("the tag suggestion model needs ").yellow(),
		style(&planned.build().len()).bold().yellow(),
		style(" derivation(s) built and ").yellow(),
		style(&planned.fetch().len()).bold().yellow(),
		style(" path(s) fetched").yellow()
	);
	let listed = planned_list
		.iter()
		.take(NAMED)
		.map(|name| format!("  {name}"));
	let more = (unnamed > 0).then(|| format!("  {} more", style(unnamed).bold()));
	let long = compiles_nccl(planned).then(|| {
		format!(
			"{}{}{}",
			style("a cold build compiles NCCL for CUDA from source, about ").green(),
			style("75 min").bold().green(),
			style(" on 8 cores").green()
		)
	});

	iter::once(header)
		.chain(listed)
		.chain(more)
		.chain(long)
		.collect()
}

pub(super) fn compiles_nccl(planned: &Log) -> bool {
	planned
		.build()
		.iter()
		.any(|name| name.split('-').any(|part| part == NCCL))
}
