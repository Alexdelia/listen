use std::sync::Arc;

use crate::{
	ask, cache::username, declaration::parse, endpoint::Remote, meta_brainz::Limiter, place::Place,
	world::World,
};

use super::{
	age::days_since_added,
	analyze::analyze,
	dump::{Access, Held},
	interactive::{self, Desk},
	listened::{dumped, listened},
	meta,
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
	let held = held(world, place, &name, request)?;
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
		let mut desk = Desk {
			err: &mut *world.err,
			out: &mut *world.out,
			term: &world.term,
		};
		return interactive::run(&mut desk, world.run.as_ref(), place, &analysis, &name);
	}

	render(&mut *world.out, &mut *world.err, &analysis, place, &name)
}

fn held(
	world: &mut World,
	place: &Place<'_>,
	name: &str,
	request: Request<'_>,
) -> miette::Result<Option<Held>> {
	let decide = ask::Terminal(world.term.clone());
	let access = Access {
		cache: place.cache,
		clock: world.clock.as_ref(),
		decide: &decide,
		run: world.run.as_ref(),
	};

	dumped(
		&access,
		&mut *world.out,
		&mut *world.err,
		name,
		request.refresh,
		request.api,
	)
}
