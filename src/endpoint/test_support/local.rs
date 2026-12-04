use std::{sync::Arc, time::SystemTime};

use listen_agent::test_support::{Answer, Server};
use listen_clock::{Clock, test_support::Manual};
use ureq::Agent;

use crate::{
	endpoint::{Endpoint, Remote},
	meta_brainz::{Limiter, test_support::permissive},
};

pub(crate) struct Local {
	pub agent: Agent,
	pub clock: Arc<Manual>,
	pub endpoint: Endpoint,
	pub limiter: Limiter,
	pub server: Server,
}

impl Local {
	pub(crate) fn in_turn(answer_list: Vec<Answer>) -> Self {
		Self::on(Server::in_turn(answer_list).expect("a loopback port"))
	}

	fn on(server: Server) -> Self {
		let clock = Arc::new(Manual::at(SystemTime::UNIX_EPOCH));
		let shared: Arc<dyn Clock> = Arc::<Manual>::clone(&clock);

		Self {
			agent: listen_agent::status_kept_agent_on(shared),
			clock,
			endpoint: Endpoint::pointed_at(server.origin()),
			limiter: permissive(),
			server,
		}
	}

	pub(crate) fn remote(&self) -> Remote<'_> {
		Remote {
			agent: &self.agent,
			clock: self.clock.as_ref(),
			endpoint: &self.endpoint,
			limiter: &self.limiter,
		}
	}
}
