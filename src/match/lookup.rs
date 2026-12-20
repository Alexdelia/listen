use listen_process::Run;
use musicbrainz_rs::MusicBrainzClient;
use ureq::Agent;

use crate::endpoint::Endpoint;

use super::Suggest;

pub(super) struct Lookup<'lookup> {
	pub agent: &'lookup Agent,
	pub client: &'lookup MusicBrainzClient,
	pub endpoint: &'lookup Endpoint,
	pub run: &'lookup dyn Run,
	pub suggest: &'lookup dyn Suggest,
}
