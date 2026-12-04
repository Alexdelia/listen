use crate::{declaration::Source, meta_brainz::Limiter, world::World};

use super::{
	super::{ensure_target::ensure_artist, request::Request},
	built::Built,
	remote,
};

pub(super) fn artist(
	world: &World,
	request: Request<'_>,
	mbid: Source,
	limiter: &Limiter,
) -> miette::Result<Built> {
	ensure_artist(request.source)?;
	let fed = vec![remote::listen_count(world, mbid, request.sort, limiter)?];

	Ok(Built { fed, local: None })
}
