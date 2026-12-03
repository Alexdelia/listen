use std::io::Write;

use console::style;

use crate::progress;

pub(super) fn unpacked_unstamped(err: &mut dyn Write, name: &str) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"{}{}{}",
			style("the unpacked dump ").yellow(),
			style(name).bold().yellow(),
			style(
				" carries no readable timestamp, \
		its listens stay out of the counts until it is fetched again"
			)
			.yellow()
		),
	)
}

pub(super) fn counts_unreadable(err: &mut dyn Write, reached: &str) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"{}{}{}{}{}",
			style("the counts stop at ").yellow(),
			style(reached).bold().yellow(),
			style(
				", which is no timestamp to hold a dump against, \
		nothing is folded onto them, "
			)
			.yellow(),
			style("--refresh").bold().yellow(),
			style(" reads the dump up again to clear it").yellow()
		),
	)
}

pub(super) fn window_unstamped(err: &mut dyn Write, name: &str) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"{}{}",
			style(name).bold().yellow(),
			style(
				" carries no timestamp the counts can be held against, \
		nothing of it is folded in and the window it covers is left for the next one to miss"
			)
			.yellow()
		),
	)
}

pub(super) fn out_of_reach(err: &mut dyn Write, reached: &str, start: &str) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"{}{}{}{}{}",
			style("nothing published covers ").yellow(),
			style(reached).bold().yellow(),
			style(" to ").yellow(),
			style(start).bold().yellow(),
			style(
				", \
		those listens stay out of the count"
			)
			.yellow()
		),
	)
}

pub(super) fn already_counted(err: &mut dyn Write, name: &str) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"{}{}",
			style(name).bold().yellow(),
			style(
				" reaches back into what the count already holds, \
		skipped rather than counted twice"
			)
			.yellow()
		),
	)
}

pub(super) fn stays_out(err: &mut dyn Write, reached: &str, end: &str) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"{}{}{}{}",
			style(reached).bold().yellow(),
			style(" to ").yellow(),
			style(end).bold().yellow(),
			style(" stays out of the count with it").yellow()
		),
	)
}
