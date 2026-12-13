use std::sync::Arc;

use ureq::Agent;

use super::clock::fixed;

pub(crate) fn agent() -> Agent {
	listen_agent::agent_on(Arc::new(fixed()))
}

pub(crate) fn status_kept() -> Agent {
	listen_agent::status_kept_agent_on(Arc::new(fixed()))
}
