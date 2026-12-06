use listen_clock::Clock;
use listen_process::Run;
use ureq::Agent;

use super::listener::{self, Search};

pub const OVER: &str = "https://data.metabrainz.org/pub/musicbrainz";

pub(crate) fn named(
	run: &dyn Run,
	clock: &dyn Clock,
	agent: &Agent,
	over: &str,
	username: &str,
	past: Option<u64>,
) -> miette::Result<Search> {
	listener::named(run, clock, agent, over, username, past)
}
