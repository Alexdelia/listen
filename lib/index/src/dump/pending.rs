use std::path::Path;

use console::style;
use listen_terminal::Complaint;

use crate::{board::Chain, decide::Decide, progress};

use super::incremental::{self, Pending};

pub(crate) fn pending(covered: &str, through: Option<u32>) -> miette::Result<Vec<Pending>> {
	incremental::pending(covered, through)
}

pub(crate) fn chain(pending: &[&Pending]) -> Chain {
	Chain {
		dump: u64::try_from(pending.len()).unwrap_or_default(),
		byte: weight(pending),
	}
}

pub(crate) fn offered(
	pending: &[&Pending],
	saying: &str,
	decide: &dyn Decide,
) -> miette::Result<bool> {
	if pending.is_empty() {
		return Ok(true);
	}

	progress::say(
		&mut Complaint,
		format!(
			"\n{} {}{}{}",
			style(pending.len()).dim().bold(),
			style(format!("{saying}, ")).dim(),
			style(progress::bytes(weight(pending)))
				.dim()
				.bold()
				.yellow(),
			style(", each read once then deleted").dim()
		),
	)?;

	progress::confirm(decide, "download", true)
}

pub(crate) fn weight(pending: &[&Pending]) -> u64 {
	incremental::weight(pending)
}

pub(crate) fn room(root: &Path, pending: &[&Pending], at_once: u64) -> miette::Result<()> {
	incremental::room(root, pending, at_once)
}
