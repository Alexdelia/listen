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
	let dir = index::dir()?;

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
		user_stat::derive(&dir)?;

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
	recording_listener::derive(&dir)?;

	dump::artist_link(
		&System,
		&Wall,
		&mut Complaint,
		keep::requested(),
		&listen_cache::root()?,
		&dir.join(index::layout::ARTIST_LINK),
		decide,
	)?;

	index::open(&dir)
}
