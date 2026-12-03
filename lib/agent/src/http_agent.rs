use std::sync::{Arc, LazyLock};

use listen_clock::{Clock, Wall};
use ureq::{Agent, config::ConfigBuilder, typestate::AgentScope};

use crate::{gate::gate, identity::USER_AGENT};

static SHARED: LazyLock<Agent> = LazyLock::new(|| agent_on(Arc::new(Wall)));

static STATUS_KEPT: LazyLock<Agent> = LazyLock::new(|| status_kept_agent_on(Arc::new(Wall)));

#[must_use]
pub fn shared() -> &'static Agent {
	&SHARED
}

#[must_use]
pub fn status_kept() -> &'static Agent {
	&STATUS_KEPT
}

#[must_use]
pub(crate) fn agent_on(clock: Arc<dyn Clock>) -> Agent {
	identified(clock).build().into()
}

#[must_use]
pub(crate) fn status_kept_agent_on(clock: Arc<dyn Clock>) -> Agent {
	identified(clock).http_status_as_error(false).build().into()
}

fn identified(clock: Arc<dyn Clock>) -> ConfigBuilder<AgentScope> {
	Agent::config_builder()
		.user_agent(USER_AGENT)
		.middleware(gate(clock))
}
