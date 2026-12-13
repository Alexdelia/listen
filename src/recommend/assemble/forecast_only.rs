use crate::{place::Place, world::World};

use super::{
	super::{
		ensure_target::ensure_local_target, forecast, island, local, mode::Mode, request::Request,
	},
	built::Built,
	local_feed,
};

pub(super) fn forecast_only(
	world: &mut World,
	place: &Place<'_>,
	request: Request<'_>,
	mode: Mode,
) -> miette::Result<Option<Built>> {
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

	if request.arg.backtest {
		forecast::backtest(
			&local,
			&island::log_path(place.cache),
			place.cache,
			&mut *world.out,
		)?;

		return Ok(None);
	}

	let fed = vec![local_feed::forecast(
		world,
		&local,
		request.arg,
		mode,
		place,
	)?];

	Ok(Some(Built {
		fed,
		local: Some(local),
	}))
}
