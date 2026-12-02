mod hold;
#[cfg(test)]
mod hold_test;
mod http_agent;
mod identity;
#[cfg(test)]
mod identity_test;

pub use hold::hold;
pub use http_agent::{shared, status_kept};
pub use identity::{CLIENT, USER_AGENT};
