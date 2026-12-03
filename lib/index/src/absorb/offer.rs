use std::io::Write;

use console::style;

use super::{
	super::{
		dump::{self, Pending},
		progress,
	},
	work::Reach,
};

pub(super) fn left<'pending>(
	pending: &'pending [Pending],
	reach: &Reach,
) -> miette::Result<Vec<&'pending Pending>> {
	let reached = dump::reach(&reach.covered)?;

	Ok(pending
		.iter()
		.filter(|waiting| waiting.past(reached, reach.through))
		.collect())
}

pub(super) fn resuming(
	pending: &[Pending],
	left: &[&Pending],
	err: &mut dyn Write,
) -> miette::Result<()> {
	if left.len() == pending.len() {
		return Ok(());
	}

	progress::say(
		err,
		format!(
			"{}{}{}{}",
			style(pending.len().saturating_sub(left.len())).dim().bold(),
			style(" of them already absorbed by a previous run, ").dim(),
			style(left.len()).dim().bold(),
			style(" left").dim()
		),
	)
}
