use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use listen_agent::download_agent_on;
use listen_clock::test_support::Manual;
use listen_process::test_support::{Reply, Script};
use ureq::Agent;

use crate::{
	Source,
	dump::test_support::Served,
	test_support::{agent::agent, clock::fixed, scratch},
};

pub(crate) struct Scripted {
	agent: Agent,
	cache: PathBuf,
	clock: Manual,
	download: Agent,
	script: Script,
	served: Served,
}

impl Scripted {
	pub(crate) fn cache(&self) -> &Path {
		&self.cache
	}

	pub(crate) fn kept(&self) -> Source<'_> {
		Source {
			keep: true,
			..self.source()
		}
	}

	pub(crate) fn new(tag: &str, reply_list: Vec<Reply>) -> Self {
		let cache = scratch::of("scripted_cache", tag);
		let served = Served::of_dir(&cache.join("dump").join("from"));
		let clock = fixed();

		Self {
			agent: agent(),
			cache,
			clock,
			download: download_agent_on(Arc::new(fixed())),
			script: Script::new(reply_list),
			served,
		}
	}

	pub(crate) const fn script(&self) -> &Script {
		&self.script
	}

	pub(crate) fn source(&self) -> Source<'_> {
		Source {
			agent: &self.agent,
			cache: &self.cache,
			clock: &self.clock,
			download: &self.download,
			keep: false,
			over: self.served.base(),
			run: &self.script,
		}
	}
}
