use crate::{meta_brainz::Limiter, world::World};

use super::{
	super::{
		feed::Fed, local::Local, mode::Mode, place::Place, request::Request, selection,
		target::Target,
	},
	artist::artist,
	forecast_only::forecast_only,
	island_only::island_only,
	username::username,
};

pub(in crate::recommend) struct Built {
	pub fed: Vec<Fed>,
	pub local: Option<Local>,
}

pub(in crate::recommend) fn built(
	world: &mut World,
	place: &Place<'_>,
	request: Request<'_>,
	mode: Mode,
	limiter: &Limiter,
) -> miette::Result<Option<Built>> {
	if selection::island_only(request.source) {
		return island_only(world, place, request, mode).map(Some);
	}

	if selection::forecast_only(request.source) {
		return forecast_only(world, place, request, mode);
	}

	match mode.target(place, &world.term, &mut *world.out, request.target)? {
		Target::Artist(mbid) => artist(world, request, mbid, limiter).map(Some),
		Target::Username(name) => username(world, place, request, mode, &name, limiter).map(Some),
	}
}
