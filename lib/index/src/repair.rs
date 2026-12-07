use std::{io::Write, path::Path};

use crate::{
	Decide, Source,
	dump::{self, Listen},
	index,
	standing::STANDING,
};

pub(super) fn repaired(
	dir: &Path,
	source: &Source<'_>,
	err: &mut dyn Write,
	decide: &dyn Decide,
) -> miette::Result<Option<Listen>> {
	let meta = index::meta::read(dir)?;

	if meta.gap.is_empty() {
		return Ok(None);
	}

	let Some(dump) = dump::listed(
		err,
		dump::repairable(source.run, source.cache, &meta.dump),
		STANDING,
	)?
	.flatten() else {
		return Ok(None);
	};

	dump::repair(
		source.run,
		source.clock,
		err,
		source.keep,
		source.cache,
		&dump,
		decide,
	)
}
