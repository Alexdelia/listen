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
#[cfg(test)]
mod test_support;

pub use hold::hold;
pub use http_agent::{shared, status_kept};
pub use identity::{CLIENT, USER_AGENT};
