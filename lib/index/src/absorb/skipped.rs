use std::path::Path;

use console::style;

use super::{
	super::{
		index::{self, Meta},
		progress,
	},
	work::Reach,
};

pub(super) fn skipped(dir: &Path, held: &Meta, reach: &Reach) -> miette::Result<()> {
	progress::say(style("nothing absorbed").dim().to_string());

	if reach.through == held.through && reach.gap.len() == held.gap.len() {
		return Ok(());
	}

	index::meta::write(
		dir,
		&Meta {
			reached: Some(reach.covered.clone()),
			through: reach.through,
			gap: reach.gap.clone(),
			absorbed: held.absorbed + reach.absorbed,
			..held.clone()
		},
	)?;

	if reach.gap.len() == held.gap.len() {
		return Ok(());
	}

	progress::say(
		style("the window those dumps left uncovered is recorded on the index")
			.yellow()
			.to_string(),
	);

	Ok(())
}
