use std::path::{Path, PathBuf};

use crate::{declaration::Source, library};

const DIR: &str = "prefetch";
pub(super) const PARTIAL: &str = "partial";
const ORIGIN: &str = "url";

pub(crate) struct Prefetch {
	pub(super) dir: PathBuf,
}

impl Prefetch {
	pub(crate) fn cached() -> miette::Result<Self> {
		listen_cache::root().map(|root| Self::in_cache(&root))
	}

	pub(crate) fn in_cache(root: &Path) -> Self {
		Self::at(root.join(DIR))
	}

	pub(super) const fn at(dir: PathBuf) -> Self {
		Self { dir }
	}

	pub(super) fn complete(&self, source: Source) -> PathBuf {
		recording_in(&self.dir, source)
	}

	pub(super) fn partial(&self, source: Source) -> PathBuf {
		recording_in(&self.dir.join(PARTIAL), source)
	}

	pub(super) fn origin(&self, source: Source) -> PathBuf {
		self.dir.join(source.to_string()).with_extension(ORIGIN)
	}
}

fn recording_in(dir: &Path, source: Source) -> PathBuf {
	dir.join(source.to_string())
		.with_extension(library::recording::EXT)
}
