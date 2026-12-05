use std::sync::Arc;

use listen_agent::{agent_on, test_support::Answer};
use listen_clock::{Clock, test_support::Manual};
use listen_process::test_support::{Reply, Script};
use musicbrainz_rs::MusicBrainzClient;
use ureq::Agent;

use crate::{endpoint::test_support::Local, r#match::lookup::Lookup, music_brainz::client};

pub(in crate::r#match) struct Bench {
	pub agent: Agent,
	pub client: MusicBrainzClient,
	pub local: Local,
	pub script: Script,
}

impl Bench {
	pub(in crate::r#match) fn lookup(&self) -> Lookup<'_> {
		Lookup {
			agent: &self.agent,
			client: &self.client,
			endpoint: &self.local.endpoint,
			run: &self.script,
		}
	}

	pub(in crate::r#match) fn new(answer_list: Vec<Answer>, reply_list: Vec<Reply>) -> Self {
		let local = Local::in_turn(answer_list);
		let clock: Arc<dyn Clock> = Arc::<Manual>::clone(&local.clock);

		Self {
			agent: agent_on(clock),
			client: client(&local.endpoint, &local.agent, &local.limiter),
			local,
			script: Script::new(reply_list),
		}
	}
}
