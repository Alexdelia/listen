use std::path::{Path, PathBuf};

use listen_clock::test_support::Manual;
use listen_process::test_support::{Reply, Script};

use crate::{
	own::Source,
	test_support::{clock::fixed, scratch},
};

const OVER: &str = "http://listens.test";

pub(in crate::own) struct Scripted {
	cache: PathBuf,
	clock: Manual,
	script: Script,
}

impl Scripted {
	pub(in crate::own) fn cache(&self) -> &Path {
		&self.cache
	}

	pub(in crate::own) fn kept(&self) -> Source<'_> {
		Source {
			keep: true,
			..self.source()
		}
	}

	pub(in crate::own) fn new(tag: &str, reply_list: Vec<Reply>) -> Self {
		Self {
			cache: scratch::of("own_cache", tag),
			clock: fixed(),
			script: Script::new(reply_list),
		}
	}

	pub(in crate::own) const fn script(&self) -> &Script {
		&self.script
	}

	pub(in crate::own) fn source(&self) -> Source<'_> {
		Source {
			cache: &self.cache,
			clock: &self.clock,
			keep: false,
			over: OVER,
			run: &self.script,
		}
	}
}
