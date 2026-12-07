use std::sync::Arc;

use listen_clock::Clock;
use ureq::{Agent, config::ConfigBuilder, typestate::AgentScope};

use crate::{gate::gate, identity::USER_AGENT};

#[must_use]
pub fn agent_on(clock: Arc<dyn Clock>) -> Agent {
	identified(clock).build().into()
}

#[must_use]
pub fn status_kept_agent_on(clock: Arc<dyn Clock>) -> Agent {
	identified(clock).http_status_as_error(false).build().into()
}

fn identified(clock: Arc<dyn Clock>) -> ConfigBuilder<AgentScope> {
	Agent::config_builder()
		.user_agent(USER_AGENT)
		.middleware(gate(clock))
}
