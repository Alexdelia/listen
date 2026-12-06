use std::path::Path;

use crate::{library::recording, meta_brainz::limiter, place::Place, world::World};

use super::{request::Request, session::session};

pub(crate) fn run(
	world: &mut World,
	path: &Path,
	username: Option<&str>,
	refresh: bool,
	interactive: bool,
	api: bool,
) -> miette::Result<()> {
	listen_cache::root().map_or_else(Err, |cache| {
		session(
			world,
			&Place {
				cache: &cache,
				declaration: path,
				recording: Path::new(recording::DIR),
			},
			&limiter(),
			Request {
				api,
				interactive,
				refresh,
				username,
			},
		)
	})
}
