use std::io::Write;

use console::style;

use crate::{board::Chain, decide::Decide, progress};

use super::incremental::{self, Pending};

pub(crate) fn chain(pending: &[&Pending]) -> Chain {
	Chain {
		dump: u64::try_from(pending.len()).unwrap_or_default(),
		byte: incremental::weight(pending),
	}
}

pub(crate) fn offered(
	err: &mut dyn Write,
	pending: &[&Pending],
	saying: &str,
	decide: &dyn Decide,
) -> miette::Result<bool> {
	if pending.is_empty() {
		return Ok(true);
	}

	progress::say(
		err,
		format!(
			"\n{} {}{}{}",
			style(pending.len()).dim().bold(),
			style(format!("{saying}, ")).dim(),
			style(progress::bytes(incremental::weight(pending)))
				.dim()
				.bold()
				.yellow(),
			style(", each read once then deleted").dim()
		),
	)?;

	progress::confirm(decide, "download", true)
}
