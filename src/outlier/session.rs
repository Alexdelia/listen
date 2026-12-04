use std::sync::Arc;

use crate::{
	cache::username, declaration::parse, endpoint::Remote, meta_brainz::Limiter, world::World,
};

use super::{
	age::days_since_added,
	analyze::analyze,
	interactive,
	listened::{dumped, listened},
	meta,
	place::Place,
	render::render,
	request::Request,
};

pub(super) fn session(
	world: &mut World,
	place: &Place<'_>,
	limiter: &Limiter,
	request: Request<'_>,
) -> miette::Result<()> {
	let name = username::resolve(place.cache, &world.term, &mut *world.out, request.username)?;

	let list = parse::parse(place.declaration)?;
	let held = dumped(&name, request.refresh, request.api)?;
	let agent = listen_agent::status_kept_agent_on(Arc::clone(&world.clock));
	let remote = Remote {
		agent: &agent,
		clock: world.clock.as_ref(),
		endpoint: &world.endpoint,
		limiter,
	};
	let listened = listened(
		&remote,
		place.cache,
		&mut *world.out,
		&mut *world.err,
		&name,
		request.refresh,
		held.as_ref(),
	)?;
	let age = days_since_added(world.run.as_ref(), world.clock.as_ref(), place.declaration)?;
	let meta = meta::declared(place.recording, &list);

	let analysis = analyze(&list, &listened.count, &age, &meta, &listened.covered);

	if request.interactive {
		return interactive::run(&analysis, place.declaration, &name);
	}

	render(&mut *world.out, &mut *world.err, &analysis, place, &name)
}
