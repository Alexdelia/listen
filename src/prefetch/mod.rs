mod adopt;
#[cfg(test)]
mod adopt_test;
mod fetch;
#[cfg(test)]
mod fetch_test;
mod prune;
#[cfg(test)]
mod prune_test;
#[cfg(test)]
mod test_support;

use std::path::{Path, PathBuf};

use crate::{declaration::Source, library};

const DIR: &str = "prefetch";
const PARTIAL: &str = "partial";
const ORIGIN: &str = "url";

pub(crate) struct Prefetch {
	dir: PathBuf,
}

impl Prefetch {
	pub(crate) fn cached() -> miette::Result<Self> {
		Ok(Self::at(listen_cache::root()?.join(DIR)))
	}

	const fn at(dir: PathBuf) -> Self {
		Self { dir }
	}

	fn complete(&self, source: Source) -> PathBuf {
		recording_in(&self.dir, source)
	}

	fn partial(&self, source: Source) -> PathBuf {
		recording_in(&self.dir.join(PARTIAL), source)
	}

	fn origin(&self, source: Source) -> PathBuf {
		self.dir.join(source.to_string()).with_extension(ORIGIN)
	}
}

fn recording_in(dir: &Path, source: Source) -> PathBuf {
	dir.join(source.to_string())
		.with_extension(library::recording::EXT)
}
