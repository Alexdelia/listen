use listen_clock::Wall;
use listen_process::System;
use listen_terminal::Complaint;

use crate::{
	Decide, Index, Seed,
	absorption::absorbed,
	dump, index, keep,
	rebuild::{named, rebuilt, to_build_from},
	recording_listener,
	repair::repaired,
	user_stat,
};

pub fn ensure(declared: &[Seed], decide: &dyn Decide) -> miette::Result<Index> {
	let cache = listen_cache::root()?;
	let dir = index::dir(&cache);

	if let Some(listen) = to_build_from(&dir, decide)? {
		rebuilt(
			&dir,
			&listen,
			declared,
			named()?,
			&Wall,
			keep::requested(),
			&mut Complaint,
		)?;
	} else {
		user_stat::derive(&mut Complaint, &dir)?;

		if let Some(listen) = repaired(&dir, decide)? {
			rebuilt(
				&dir,
				&listen,
				declared,
				named()?,
				&Wall,
				keep::requested(),
				&mut Complaint,
			)?;
		}
	}

	absorbed(&dir, decide)?;
	recording_listener::derive(&mut Complaint, &dir)?;

	dump::artist_link(
		&System,
		&Wall,
		&mut Complaint,
		keep::requested(),
		&cache,
		&dir.join(index::layout::ARTIST_LINK),
		decide,
	)?;

	index::open(&dir)
}
