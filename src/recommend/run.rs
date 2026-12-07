use std::path::Path;

use crate::{
	env::{self, Var},
	library::recording,
	meta_brainz::limiter,
	place::Place,
	world::World,
};

use super::{ensure_arg::ensure_arg, request::Request, session::session};

pub(crate) fn run(world: &mut World, path: &Path, request: Request<'_>) -> miette::Result<()> {
	ensure_arg(request.source, request.arg)?;

	listen_cache::root().map_or_else(Err, |cache| {
		session(
			world,
			&Place {
				cache: &cache,
				declaration: path,
				recording: Path::new(recording::DIR),
			},
			&limiter(),
			request,
			env::enabled(Var::ComputeTagSuggestion),
		)
	})
}
