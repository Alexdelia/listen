use std::path::{Path, PathBuf};

use listen_clock::test_support::Manual;
use listen_process::test_support::{Reply, Script};
use ureq::Agent;

use crate::{
	Source,
	test_support::{agent::agent, clock::fixed, scratch},
};

const OVER: &str = "http://listens.test";

pub(crate) struct Scripted {
	agent: Agent,
	cache: PathBuf,
	clock: Manual,
	script: Script,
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
		Self {
			agent: agent(),
			cache: scratch::of("scripted_cache", tag),
			clock: fixed(),
			script: Script::new(reply_list),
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
			keep: false,
			over: OVER,
			run: &self.script,
		}
	}
}
