use std::sync::Arc;

use crate::{declaration::Entry, meta_brainz::Limiter, world::World};

use super::{place::Place, rate, wiring::Wiring};

pub(super) fn rating_pending(
	world: &mut World,
	place: &Place<'_>,
	wiring: &Wiring,
	limiter: &Limiter,
	list: &[Entry],
) -> miette::Result<Option<rate::Pending>> {
	rate::pending(
		list,
		rate::client(wiring.rating, &wiring.credential, &mut *world.err)?,
		(place.cache)(),
		wire(world, limiter),
		&mut *world.err,
	)
}

fn wire(world: &World, limiter: &Limiter) -> rate::Wire {
	rate::Wire {
		agent: listen_agent::status_kept_agent_on(Arc::clone(&world.clock)),
		clock: Arc::clone(&world.clock),
		endpoint: world.endpoint.clone(),
		limiter: Arc::clone(limiter),
	}
}
