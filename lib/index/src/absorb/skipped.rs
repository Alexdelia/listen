use std::{io::Write, path::Path};

use console::style;

use super::{
	super::{
		index::{self, Meta},
		progress,
	},
	work::Reach,
};

pub(super) fn skipped(
	dir: &Path,
	held: &Meta,
	reach: &Reach,
	err: &mut dyn Write,
) -> miette::Result<()> {
	progress::say(err, style("nothing absorbed").dim().to_string())?;

	if reach.through == held.through && reach.gap.len() == held.gap.len() {
		return Ok(());
	}

	index::meta::write(
		dir,
		&Meta {
			reached: Some(reach.covered.clone()),
			through: reach.through,
			gap: reach.gap.clone(),
			absorbed: held.absorbed.saturating_add(reach.absorbed),
			..held.clone()
		},
	)?;

	if reach.gap.len() == held.gap.len() {
		return Ok(());
	}

	progress::say(
		err,
		style("the window those dumps left uncovered is recorded on the index")
			.yellow()
			.to_string(),
	)
}
