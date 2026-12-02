use super::listener::{self, Search};

pub(crate) fn named(username: &str, past: Option<u64>) -> miette::Result<Search> {
	listener::named(username, past)
}
