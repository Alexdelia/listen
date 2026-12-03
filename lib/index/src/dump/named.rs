use listen_clock::Clock;
use listen_process::Run;

use super::listener::{self, Search};

pub(crate) const OVER: &str = "https://data.metabrainz.org/pub/musicbrainz";

pub(crate) fn named(
	run: &dyn Run,
	clock: &dyn Clock,
	over: &str,
	username: &str,
	past: Option<u64>,
) -> miette::Result<Search> {
	listener::named(run, clock, over, username, past)
}
