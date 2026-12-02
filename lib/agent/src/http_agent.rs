use std::sync::LazyLock;

use crate::{hold, identity::USER_AGENT};

static SHARED: LazyLock<ureq::Agent> = LazyLock::new(|| identified().build().into());

static STATUS_KEPT: LazyLock<ureq::Agent> =
	LazyLock::new(|| identified().http_status_as_error(false).build().into());

#[must_use]
pub fn shared() -> &'static ureq::Agent {
	&SHARED
}

#[must_use]
pub fn status_kept() -> &'static ureq::Agent {
	&STATUS_KEPT
}

fn identified() -> ureq::config::ConfigBuilder<ureq::typestate::AgentScope> {
	ureq::Agent::config_builder()
		.user_agent(USER_AGENT)
		.middleware(hold::gate)
}
