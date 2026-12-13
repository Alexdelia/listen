use std::path::Path;

use listen_clock::Clock;
use listen_index::{Decide, Source, keep};
use listen_process::Run;
use ureq::Agent;

#[derive(Clone, Copy)]
pub(in crate::outlier) struct Access<'access> {
	pub agent: &'access Agent,
	pub cache: &'access Path,
	pub clock: &'access dyn Clock,
	pub decide: &'access dyn Decide,
	pub download: &'access Agent,
	pub run: &'access dyn Run,
}

impl Access<'_> {
	pub(super) fn source(&self) -> Source<'_> {
		Source {
			agent: self.agent,
			cache: self.cache,
			clock: self.clock,
			download: self.download,
			keep: keep::requested(),
			over: listen_index::OVER,
			run: self.run,
		}
	}
}
