use std::path::Path;

use listen_terminal::Complaint;

use crate::{
	Decide,
	dump::{self, Listen},
	index,
	standing::STANDING,
};

pub(super) fn repaired(dir: &Path, decide: &dyn Decide) -> miette::Result<Option<Listen>> {
	let meta = index::meta::read(dir)?;

	if meta.gap.is_empty() {
		return Ok(None);
	}

	let Some(dump) =
		dump::listed(&mut Complaint, dump::repairable(&meta.dump), STANDING)?.flatten()
	else {
		return Ok(None);
	};

	dump::repair(&dump, decide)
}
