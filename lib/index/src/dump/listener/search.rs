use listen_clock::Clock;
use listen_process::Run;
use ureq::Agent;

use super::{
	published::{latest, unread},
	read::read,
};

pub(crate) struct Search {
	pub id: Option<u32>,
	pub reach: Option<u64>,
}

pub(in crate::dump) fn named(
	run: &dyn Run,
	clock: &dyn Clock,
	agent: &Agent,
	over: &str,
	username: &str,
	past: Option<u64>,
) -> miette::Result<Search> {
	let mut search = Search {
		id: None,
		reach: past,
	};

	for published in latest(run, over)? {
		if !unread(&published, past) {
			continue;
		}

		search.reach = Some(published.reach);

		if let Some(id) = read(clock, agent, &published, username)? {
			search.id = Some(id);
			return Ok(search);
		}
	}

	Ok(search)
}
