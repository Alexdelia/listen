use crate::{place::Place, world::World};

use super::{
	super::{ensure_target::ensure_local_target, local, mode::Mode, request::Request},
	built::Built,
	local_feed,
};

pub(super) fn island_only(
	world: &mut World,
	place: &Place<'_>,
	request: Request<'_>,
	mode: Mode,
) -> miette::Result<Built> {
	ensure_local_target(request.source, request.sort, request.target)?;
	let local = mode.open(
		place,
		&local::source(
			place,
			&world.clock,
			&world.download,
			&world.agent,
			&world.run,
		),
		&mut *world.err,
		&world.term,
	)?;
	let fed = vec![local_feed::island(world, &local, request.arg, mode, place)?];

	Ok(Built {
		fed,
		local: Some(local),
	})
}
