use std::sync::Arc;

use musicbrainz_rs::{MusicBrainzClient, api_bindium::ApiClient};
use ureq::Agent;

use crate::{endpoint::Endpoint, meta_brainz::Limiter};

pub(crate) fn client(endpoint: &Endpoint, agent: &Agent, limiter: &Limiter) -> MusicBrainzClient {
	MusicBrainzClient::builder()
		.api_client(
			ApiClient::builder()
				.agent(agent.clone())
				.rate_limit(Some(Arc::clone(limiter)))
				.build(),
		)
		.musicbrainz_authority(endpoint.musicbrainz_authority.clone())
		.musicbrainz_use_https(endpoint.musicbrainz_https)
		.build()
}
