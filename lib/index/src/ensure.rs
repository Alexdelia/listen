use crate::{
	Decide, Index, Seed,
	absorption::absorbed,
	dump, index,
	rebuild::{rebuilt, to_build_from},
	recording_listener,
	repair::repaired,
	user_stat,
};

pub fn ensure(declared: &[Seed], decide: &dyn Decide) -> miette::Result<Index> {
	let dir = index::dir()?;

	if let Some(listen) = to_build_from(&dir, decide)? {
		rebuilt(&dir, &listen, declared)?;
	} else {
		user_stat::derive(&dir)?;

		if let Some(listen) = repaired(&dir, decide)? {
			rebuilt(&dir, &listen, declared)?;
		}
	}

	absorbed(&dir, decide)?;
	recording_listener::derive(&dir)?;

	dump::artist_link(&dir.join(index::layout::ARTIST_LINK), decide)?;

	index::open(&dir)
}
