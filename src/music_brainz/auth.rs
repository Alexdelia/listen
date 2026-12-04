mod acquire;
#[cfg(test)]
mod acquire_test;
mod client;
#[cfg(test)]
mod client_test;
mod held;
#[cfg(test)]
mod held_test;
mod login;
#[cfg(test)]
mod login_test;
mod scope;
mod stored;
#[cfg(test)]
mod stored_test;
#[cfg(test)]
mod test_support;
mod token;
#[cfg(test)]
mod token_test;

use scope::SCOPE;

pub(crate) use acquire::acquire;
pub(crate) use client::{Client, client};
