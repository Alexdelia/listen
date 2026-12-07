use std::{path::PathBuf, sync::Arc};

use console::Term;
use listen_clock::Clock;
use listen_process::Run;
use ureq::Agent;

use crate::{
	endpoint::Endpoint,
	env::{self, Var},
	meta_brainz::Limiter,
	music_brainz::auth,
	world::World,
};

use super::upvote::Credential;

pub(crate) type CacheRoot = dyn Fn() -> miette::Result<PathBuf> + Sync;

pub(crate) struct Suggester<'suggester> {
	pub agent: Agent,
	pub bar: Term,
	pub cache: &'suggester CacheRoot,
	pub clock: Arc<dyn Clock>,
	pub credential: Credential,
	pub enabled: bool,
	pub endpoint: Endpoint,
	pub env: fn(Var) -> miette::Result<String>,
	pub limiter: Limiter,
	pub run: Arc<dyn Run>,
	pub status_kept: Agent,
	pub term: Term,
}

impl Suggester<'static> {
	pub(crate) fn wired(world: &World, limiter: &Limiter, enabled: bool) -> Self {
		Self {
			agent: world.agent.clone(),
			bar: world.bar.clone(),
			cache: &listen_cache::root,
			clock: Arc::clone(&world.clock),
			credential: auth::client,
			enabled,
			endpoint: world.endpoint.clone(),
			env: env::get,
			limiter: Arc::clone(limiter),
			run: Arc::clone(&world.run),
			status_kept: world.status_kept.clone(),
			term: world.term.clone(),
		}
	}
}
