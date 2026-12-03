use std::path::Path;

use listen_process::System;
use listen_terminal::Complaint;

use crate::{Decide, absorb, dump, index, standing::STANDING};

pub(super) fn absorbed(dir: &Path, decide: &dyn Decide) -> miette::Result<()> {
	let meta = index::meta::read(dir)?;

	let Some(pending) = dump::listed(
		&mut Complaint,
		dump::pending(&System, meta.covered(), meta.through),
		STANDING,
	)?
	else {
		return Ok(());
	};

	if pending.is_empty() {
		return Ok(());
	}

	absorb::run(dir, &meta, &pending, decide)
}
