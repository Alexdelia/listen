use std::{fmt, path::Path};

use listen_clock::Clock;
use listen_process::Run;
use ureq::Agent;

#[derive(Clone, Copy)]
pub struct Source<'source> {
	pub agent: &'source Agent,
	pub cache: &'source Path,
	pub clock: &'source dyn Clock,
	pub download: &'source Agent,
	pub keep: bool,
	pub over: &'source str,
	pub run: &'source dyn Run,
}

impl fmt::Debug for Source<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("Source")
			.field("cache", &self.cache)
			.field("keep", &self.keep)
			.field("over", &self.over)
			.finish_non_exhaustive()
	}
}
