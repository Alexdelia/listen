use std::{io::Write, path::Path};

use crate::{
	Decide, Index, Seed, Source,
	absorption::absorbed,
	dump::{self, Listen},
	index::{self, layout::ARTIST_LINK},
	rebuild::{named, rebuilt, to_build_from},
	recording_listener,
	repair::repaired,
	user_stat,
};

pub fn ensure(
	declared: &[Seed],
	source: &Source<'_>,
	err: &mut (dyn Write + Send),
	decide: &dyn Decide,
) -> miette::Result<Index> {
	let dir = index::dir(source.cache);

	if let Some(listen) = to_build_from(&dir, source, err, decide)? {
		rebuild(&dir, &listen, declared, source, err)?;
	} else {
		user_stat::derive(&dir, source.keep, err)?;

		if let Some(listen) = repaired(&dir, source, err, decide)? {
			rebuild(&dir, &listen, declared, source, err)?;
		}
	}

	absorbed(&dir, source, err, decide)?;
	recording_listener::derive(&dir, source.keep, err)?;

	dump::artist_link(
		source.run,
		source.clock,
		err,
		source.keep,
		source.cache,
		&dir.join(ARTIST_LINK),
		decide,
	)?;

	index::open(&dir)
}

fn rebuild(
	dir: &Path,
	listen: &Listen,
	declared: &[Seed],
	source: &Source<'_>,
	err: &mut (dyn Write + Send),
) -> miette::Result<()> {
	let named = named(source, err)?;

	rebuilt(dir, listen, declared, named, source, err)
}
