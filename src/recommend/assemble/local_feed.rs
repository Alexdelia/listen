use std::sync::Arc;

use crate::{args::IslandArg, world::World};

use super::super::{feed::Fed, forecast, island, local::Local, mode::Mode, place::Place};

pub(super) fn forecast(
	world: &World,
	local: &Local,
	arg: &IslandArg,
	mode: Mode,
	place: &Place<'_>,
) -> miette::Result<Fed> {
	forecast::feed(
		local,
		arg,
		mode.log(forecast::log_path(place.cache)),
		&island::log_path(place.cache),
		place.cache,
		Arc::clone(&world.clock),
	)
}

pub(super) fn island(
	world: &World,
	local: &Local,
	arg: &IslandArg,
	mode: Mode,
	place: &Place<'_>,
) -> miette::Result<Fed> {
	island::feed(
		local,
		arg,
		mode.log(island::log_path(place.cache)),
		Arc::clone(&world.clock),
		world.term.clone(),
		place.recording,
	)
}
