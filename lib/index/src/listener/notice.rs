use std::io::Write;

use console::style;

use crate::{dump::Search, progress};

pub(super) fn looking(err: &mut dyn Write, username: &str) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"{}{}{}",
			style("looking ").dim(),
			style(username).dim().bold(),
			style(
				" up in the listens dump, \
		which is what ties a name to the number its listens are dumped under, \
		once per name"
			)
			.dim()
		),
	)
}

pub(super) fn told(
	err: &mut dyn Write,
	username: &str,
	search: &Search,
	past: Option<u64>,
) -> miette::Result<()> {
	match search.id {
		Some(id) => progress::say(
			err,
			format!(
				"{} listens as {}",
				style(username).bold(),
				style(id).bold().green()
			),
		),
		None if search.reach == past => progress::say(
			err,
			format!(
				"{}{}{}",
				style(
					"no listens dump has been published since the one \
			"
				)
				.yellow(),
				style(username).bold().yellow(),
				style(
					" was already looked for in, \
			the listener the declaration singles out is used instead"
				)
				.yellow()
			),
		),
		None => progress::say(
			err,
			format!(
				"{}{}{}",
				style("nothing was listened to under ").yellow(),
				style(username).bold().yellow(),
				style(
					" over the dump that was read, \
			the listener the declaration singles out is used instead"
				)
				.yellow()
			),
		),
	}
}

pub(super) fn nameless(err: &mut dyn Write, username: &str, reason: &str) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"{}{}{}\n{reason}",
			style("cannot look ").yellow(),
			style(username).bold().yellow(),
			style(
				" up, \
		the listener the declaration singles out is used instead"
			)
			.yellow()
		),
	)
}
