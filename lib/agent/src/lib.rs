mod gate;
mod hold;
#[cfg(test)]
mod hold_test;
mod http_agent;
#[cfg(test)]
mod http_agent_test;
mod identity;
#[cfg(test)]
mod identity_test;
#[cfg(any(test, feature = "test"))]
pub mod test_support;

pub use hold::hold;
pub use http_agent::{agent_on, download_agent_on, status_kept_agent_on};
pub use identity::{CLIENT, USER_AGENT};
