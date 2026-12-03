use std::{io::Write, path::Path};

use crate::{Decide, Source, absorb, dump, index, standing::STANDING};

pub(super) fn absorbed(
	dir: &Path,
	source: &Source<'_>,
	err: &mut (dyn Write + Send),
	decide: &dyn Decide,
) -> miette::Result<()> {
	let meta = index::meta::read(dir)?;

	let Some(pending) = dump::listed(
		err,
		dump::pending(source.run, meta.covered(), meta.through),
		STANDING,
	)?
	else {
		return Ok(());
	};

	if pending.is_empty() {
		return Ok(());
	}

	absorb::run(dir, &meta, &pending, source, err, decide)
}
