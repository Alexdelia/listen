use std::sync::Arc;

use async_std::task::block_on;

use crate::{
	args::{RecommendSort, RecommendSource},
	declaration::Source,
	endpoint::Remote,
	meta_brainz::Limiter,
	world::World,
};

use super::super::{
	collaborative_filtering,
	feed::{self, Fed},
	listen_count, selection, weekly,
};

pub(super) fn listen_count(
	world: &World,
	mbid: Source,
	sort: RecommendSort,
	limiter: &Limiter,
) -> miette::Result<Fed> {
	let agent = listen_agent::status_kept_agent_on(Arc::clone(&world.clock));
	let remote = Remote {
		agent: &agent,
		clock: world.clock.as_ref(),
		endpoint: &world.endpoint,
		limiter,
	};

	block_on(listen_count::feed(
		mbid,
		sort,
		&remote,
		&listen_agent::agent_on(Arc::clone(&world.clock)),
	))
}

pub(super) fn username(
	world: &mut World,
	name: &str,
	source: RecommendSource,
	limiter: &Limiter,
) -> miette::Result<Vec<Fed>> {
	let agent = listen_agent::status_kept_agent_on(Arc::clone(&world.clock));
	let remote = Remote {
		agent: &agent,
		clock: world.clock.as_ref(),
		endpoint: &world.endpoint,
		limiter,
	};
	let mut fed = Vec::new();

	fed.extend(weekly::feed(name, source, &remote, &mut *world.err)?);
	fed.extend(selection::collaborative_filtering(source).then(|| Fed {
		feed: Box::new(collaborative_filtering::feed(
			name.to_owned(),
			agent.clone(),
			Arc::clone(&world.clock),
			world.endpoint.clone(),
			Arc::clone(limiter),
		)),
		report: feed::Report::CollaborativeFiltering {
			username: name.to_owned(),
		},
	}));

	Ok(fed)
}
