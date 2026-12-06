use crate::{meta_brainz::Limiter, world::World};

use super::{
	assemble::{Built, built},
	feed::{self, Feed},
	mode::Mode,
	place::Place,
	request::Request,
	skip::Skip,
	stream::Stream,
	traced::{Tracing, traced},
	walk::walk,
};

pub(super) fn session(
	world: &mut World,
	place: &Place<'_>,
	limiter: &Limiter,
	request: Request<'_>,
	suggesting: bool,
) -> miette::Result<()> {
	let mode = Mode::of(request.trace);

	let Some(Built { fed, local }) = built(world, place, request, mode, limiter)? else {
		return Ok(());
	};

	let (feed, report): (Vec<Box<dyn Feed>>, Vec<feed::Report>) =
		fed.into_iter().map(|each| (each.feed, each.report)).unzip();
	let mut skip = Skip::load(place.declaration, place.cache)?;
	let mut stream = Stream::new(feed, request.unlistened);

	match mode {
		Mode::Interactive => walk(
			world,
			place,
			limiter,
			report,
			&mut stream,
			&mut skip,
			suggesting,
		),
		Mode::Trace { limit } => traced(
			&mut *world.out,
			request,
			&Tracing {
				limit,
				recording: place.recording,
			},
			local.as_ref(),
			report,
			&mut stream,
			&mut skip,
		),
	}
}
