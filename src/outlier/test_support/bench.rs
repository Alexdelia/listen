use std::{
	path::Path,
	sync::Arc,
	time::{Duration, SystemTime},
};

use listen_clock::test_support::Manual;
use listen_process::test_support::{Reply, Script};
use ureq::Agent;

use crate::{outlier::dump::Access, test_support::Scratch};

use super::accept::Accept;

const THREE_DAY_PAST_THE_DUMP: u64 = 1_784_073_604;

pub(in crate::outlier) struct Bench {
	pub agent: Agent,
	pub clock: Manual,
	pub run: Script,
	pub scratch: Scratch,
}

impl Bench {
	pub(in crate::outlier) fn access(&self) -> Access<'_> {
		Access {
			agent: &self.agent,
			cache: self.cache(),
			clock: &self.clock,
			decide: &Accept,
			download: &self.agent,
			run: &self.run,
		}
	}

	pub(in crate::outlier) fn cache(&self) -> &Path {
		self.scratch.path()
	}

	pub(in crate::outlier) fn new(name: &str) -> Self {
		Self {
			agent: listen_agent::agent_on(Arc::new(three_day_past_the_dump())),
			clock: three_day_past_the_dump(),
			run: Script::new(Vec::new()),
			scratch: Scratch::new(name),
		}
	}

	pub(in crate::outlier) fn replying(&mut self, reply_list: Vec<Reply>) {
		self.run = Script::new(reply_list);
	}
}

fn three_day_past_the_dump() -> Manual {
	Manual::at(
		SystemTime::UNIX_EPOCH
			.checked_add(Duration::from_secs(THREE_DAY_PAST_THE_DUMP))
			.expect("a time after the epoch"),
	)
}
