mod hold;
#[cfg(test)]
mod hold_test;
#[cfg(test)]
mod lib_test;

use std::sync::LazyLock;

use const_format::concatcp;

pub use hold::hold;

const APP: &str = "Alexdelia_declarative_listen";
const CONTACT: &str = "https://github.com/Alexdelia/listen";

pub const CLIENT: &str = concatcp!(APP, "-", env!("CARGO_PKG_VERSION"));

pub const USER_AGENT: &str = concatcp!(APP, "/", env!("CARGO_PKG_VERSION"), " ( ", CONTACT, " )");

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
