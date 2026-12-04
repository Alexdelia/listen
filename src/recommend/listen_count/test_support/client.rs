use std::{sync::Arc, time::SystemTime};

use listen_agent::agent_on;
use listen_clock::test_support::Manual;
use musicbrainz_rs::MusicBrainzClient;

use crate::{endpoint::test_support::Local, music_brainz::client};

pub(in crate::recommend::listen_count) fn client_on(local: &Local) -> MusicBrainzClient {
	client(
		&local.endpoint,
		&agent_on(Arc::new(Manual::at(SystemTime::UNIX_EPOCH))),
		&local.limiter,
	)
}
