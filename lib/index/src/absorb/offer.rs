use console::style;
use listen_terminal::Complaint;

use super::{
	super::{
		dump::{self, Pending},
		progress,
	},
	work::Reach,
};

pub(super) fn left<'a>(pending: &'a [Pending], reach: &Reach) -> miette::Result<Vec<&'a Pending>> {
	let reached = dump::reach(&reach.covered)?;

	Ok(pending
		.iter()
		.filter(|pending| pending.past(reached, reach.through))
		.collect())
}

pub(super) fn resuming(pending: &[Pending], left: &[&Pending]) -> miette::Result<()> {
	if left.len() == pending.len() {
		return Ok(());
	}

	progress::say(
		&mut Complaint,
		format!(
			"{}{}{}{}",
			style(pending.len() - left.len()).dim().bold(),
			style(" of them already absorbed by a previous run, ").dim(),
			style(left.len()).dim().bold(),
			style(" left").dim()
		),
	)
}
