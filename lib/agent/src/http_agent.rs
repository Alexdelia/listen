use std::{sync::Arc, time::Duration};

use listen_clock::Clock;
use ureq::{Agent, config::ConfigBuilder, typestate::AgentScope};

use crate::{gate::gate, identity::USER_AGENT};

const CONNECT: Duration = Duration::from_secs(30);
const READ: Duration = Duration::from_secs(60);
const RESPONSE: Duration = Duration::from_secs(60);

#[must_use = "only requests sent through the returned agent are identified and held back"]
pub fn agent_on(clock: Arc<dyn Clock>) -> Agent {
	identified(clock).build().into()
}

#[must_use = "only downloads sent through the returned agent get its timeouts"]
pub fn download_agent_on(clock: Arc<dyn Clock>) -> Agent {
	identified(clock)
		.http_status_as_error(false)
		.timeout_connect(Some(CONNECT))
		.timeout_per_read(Some(READ))
		.timeout_recv_response(Some(RESPONSE))
		.build()
		.into()
}

#[must_use = "only requests sent through the returned agent keep an error status as a response"]
pub fn status_kept_agent_on(clock: Arc<dyn Clock>) -> Agent {
	identified(clock).http_status_as_error(false).build().into()
}

fn identified(clock: Arc<dyn Clock>) -> ConfigBuilder<AgentScope> {
	Agent::config_builder()
		.user_agent(USER_AGENT)
		.middleware(gate(clock))
}
