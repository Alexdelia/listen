use std::sync::Arc;

use listen_agent::{agent_on, test_support::Answer};
use listen_clock::{Clock, test_support::Manual};
use listen_process::test_support::{Reply, Script};
use musicbrainz_rs::MusicBrainzClient;
use ureq::Agent;

use crate::{
	endpoint::test_support::Local,
	r#match::{lookup::Lookup, reach::Reach, test_support::Suggested},
	music_brainz::client,
};

pub(in crate::r#match) struct Bench {
	pub agent: Agent,
	pub client: MusicBrainzClient,
	pub clock: Arc<dyn Clock>,
	pub local: Local,
	pub script: Script,
	pub suggested: Suggested,
}

impl Bench {
	pub(in crate::r#match) fn lookup(&self) -> Lookup<'_> {
		Lookup {
			agent: &self.agent,
			client: &self.client,
			endpoint: &self.local.endpoint,
			run: &self.script,
			suggest: &self.suggested,
		}
	}

	pub(in crate::r#match) fn new(answer_list: Vec<Answer>, reply_list: Vec<Reply>) -> Self {
		let local = Local::in_turn(answer_list);
		let clock: Arc<dyn Clock> = Arc::<Manual>::clone(&local.clock);

		Self {
			agent: agent_on(Arc::clone(&clock)),
			client: client(&local.endpoint, &local.agent, &local.limiter),
			clock,
			local,
			script: Script::new(reply_list),
			suggested: Suggested::default(),
		}
	}

	pub(in crate::r#match) fn reach(&self) -> Reach<'_> {
		Reach {
			agent: &self.agent,
			clock: &self.clock,
			endpoint: &self.local.endpoint,
			limiter: &self.local.limiter,
			run: &self.script,
			suggest: &self.suggested,
		}
	}
}
