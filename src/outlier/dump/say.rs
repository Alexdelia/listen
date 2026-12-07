use std::io::Write;

use console::style;
use jiff::{Timestamp, fmt::strtime};
use listen_clock::Clock;
use miette::IntoDiagnostic as _;

use crate::format::{DATE_FORMAT, TIME_FORMAT};

use super::Held;

pub(super) fn another_dump(out: &mut dyn Write, unpacked: &str) -> miette::Result<()> {
	writeln!(
		out,
		"{}{}{}",
		style(
			"the dump unpacked is not the one the counts were read off, \
		reading "
		)
		.yellow(),
		style(&unpacked).bold().yellow(),
		style(" up and asking for every incremental since").yellow()
	)
	.into_diagnostic()
}

pub(super) fn merged_in(out: &mut dyn Write) -> miette::Result<()> {
	writeln!(
		out,
		"{}",
		style(
			"the cached count cannot tell the dump from what was folded onto it, \
		reading the dump up again and asking for every incremental since"
		)
		.yellow()
	)
	.into_diagnostic()
}

pub(super) fn stuck_at(out: &mut dyn Write, reached: &str) -> miette::Result<()> {
	writeln!(
		out,
		"{}{}{}",
		style("the counts stopped at ").yellow(),
		style(&reached).bold().yellow(),
		style(
			", which no dump can be held against, \
		reading the dump up again and asking for every incremental since"
		)
		.yellow()
	)
	.into_diagnostic()
}

pub(super) fn reading(out: &mut dyn Write) -> miette::Result<()> {
	writeln!(
		out,
		"{}",
		style("reading own listen off the unpacked dump, once per dump").dim()
	)
	.into_diagnostic()
}

pub(super) fn announce(
	out: &mut dyn Write,
	clock: &dyn Clock,
	username: &str,
	held: &Held,
) -> miette::Result<()> {
	writeln!(
		out,
		"{} recording off the dump for {}, covering up to \
		{} {}{}{}\n",
		style(&held.recording()).bold().green(),
		style(&username).bold(),
		style(&at(held.reached_at())).bold(),
		style(format!(
			"({day} day ago, last listen {last}, \
		",
			day = held.ago(clock)?,
			last = at(held.covered)
		))
		.dim(),
		style("--refresh").dim().bold(),
		style(" to read the dump again)").dim()
	)
	.into_diagnostic()
}

pub(super) fn at(second: i64) -> String {
	Timestamp::from_second(second)
		.ok()
		.and_then(|moment| strtime::format(format!("{DATE_FORMAT} {TIME_FORMAT}"), moment).ok())
		.unwrap_or_default()
}
