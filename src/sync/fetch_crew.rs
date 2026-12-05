use std::{path::PathBuf, sync::Arc};

use ureq::Agent;

use crate::{endpoint::Endpoint, env::Var, meta_brainz::Limiter, world::World};

use super::{fetch::Fetching, place::Place, wiring::Wiring};

pub(super) struct FetchCrew {
	pub agent: Agent,
	pub endpoint: Endpoint,
	pub fetching: Fetching,
	pub limiter: Limiter,
	pub playlist_dir: PathBuf,
}

pub(super) fn fetch_crew(
	world: &World,
	place: &Place<'_>,
	wiring: &Wiring,
	limiter: &Limiter,
	gain_ready: bool,
) -> FetchCrew {
	FetchCrew {
		agent: listen_agent::agent_on(Arc::clone(&world.clock)),
		endpoint: world.endpoint.clone(),
		fetching: Fetching {
			cache_root: (place.cache)(),
			client_id: Box::new({
				let env = wiring.env;
				move || env(Var::SoundcloudClientId)
			}),
			gain_ready,
			is_song: Box::new(wiring.is_song),
			recording_dir: place.library.recording.to_path_buf(),
			run: Arc::clone(&world.run),
		},
		limiter: Arc::clone(limiter),
		playlist_dir: place.library.playlist.to_path_buf(),
	}
}
