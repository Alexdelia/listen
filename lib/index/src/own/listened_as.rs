use std::io::Write;

use crate::{Source, index, listener};

pub(super) fn listened_as(
	source: &Source<'_>,
	err: &mut dyn Write,
	username: &str,
) -> miette::Result<Option<u32>> {
	let named = listener::of(
		source.run,
		source.clock,
		source.agent,
		err,
		source.over,
		source.cache,
		username,
	)?;

	Ok(named.or_else(|| index::meta::own(&index::dir(source.cache))))
}
