use listen_index as index;

use crate::{args::IslandArg, meta_brainz::Limiter, place::Place, world::World};

use super::{
	super::{
		ensure_target::ensure_username, feed::Fed, island, local, local::Local, mode::Mode,
		request::Request, selection,
	},
	built::Built,
	local_feed, remote,
};

type LocalFeed = fn(&World, &Local, &IslandArg, Mode, &Place<'_>) -> miette::Result<Fed>;

pub(super) fn username(
	world: &mut World,
	place: &Place<'_>,
	request: Request<'_>,
	mode: Mode,
	name: &str,
	limiter: &Limiter,
) -> miette::Result<Built> {
	ensure_username(request.source, request.sort)?;
	let mut fed = remote::username(world, name, request.source, limiter)?;

	let Some((local, local_fed)) = local_fed(world, place, request, mode)? else {
		return Ok(Built { fed, local: None });
	};

	fed.extend(local_fed);

	Ok(Built {
		fed,
		local: Some(local),
	})
}

fn local_fed(
	world: &mut World,
	place: &Place<'_>,
	request: Request<'_>,
	mode: Mode,
) -> miette::Result<Option<(Local, Vec<Fed>)>> {
	let island = selection::island(request.source);
	let forecast = selection::forecast(request.source);

	if !island && !forecast {
		return Ok(None);
	}

	if !index::ready(place.cache) {
		island::absent(&mut *world.err)?;

		return Ok(None);
	}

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
	let source: [(bool, LocalFeed); 2] = [
		(island, local_feed::island),
		(forecast, local_feed::forecast),
	];
	let fed = source
		.into_iter()
		.filter(|&(wanted, _)| wanted)
		.map(|(_, feed)| feed(world, &local, request.arg, mode, place))
		.collect::<miette::Result<Vec<_>>>()?;

	Ok(Some((local, fed)))
}
