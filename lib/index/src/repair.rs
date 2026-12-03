use std::path::Path;

use listen_clock::Wall;
use listen_process::System;
use listen_terminal::Complaint;

use crate::{
	Decide,
	dump::{self, Listen},
	index, keep,
	standing::STANDING,
};

pub(super) fn repaired(dir: &Path, decide: &dyn Decide) -> miette::Result<Option<Listen>> {
	let meta = index::meta::read(dir)?;

	if meta.gap.is_empty() {
		return Ok(None);
	}

	let Some(dump) = dump::listed(
		&mut Complaint,
		listen_cache::root().and_then(|cache| dump::repairable(&System, &cache, &meta.dump)),
		STANDING,
	)?
	.flatten() else {
		return Ok(None);
	};

	dump::repair(
		&System,
		&Wall,
		&mut Complaint,
		keep::requested(),
		&listen_cache::root()?,
		&dump,
		decide,
	)
}
