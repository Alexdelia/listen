mod acquire;
mod client;
mod held;
#[cfg(test)]
mod held_test;
mod login;
#[cfg(test)]
mod login_test;
mod scope;
mod token;
#[cfg(test)]
mod token_test;

use scope::SCOPE;

pub(crate) use acquire::acquire;
pub(crate) use client::{Client, client};
