use std::path::{Path, PathBuf};

use listen_clock::Clock;
use listen_process::Run;

use crate::{declaration::Source, library};

use super::{adopt::adopt, discard::discard, fetch::fetch, prune::prune};

const DIR: &str = "prefetch";
pub(super) const PARTIAL: &str = "partial";
const ORIGIN: &str = "url";

pub(crate) struct Prefetch {
	pub dir: PathBuf,
}

impl Prefetch {
	pub(crate) fn adopt(
		&self,
		source: Source,
		target: &Path,
		carried: &[String],
	) -> miette::Result<bool> {
		adopt(self, source, target, carried)
	}

	pub(super) const fn at(dir: PathBuf) -> Self {
		Self { dir }
	}

	pub(super) fn complete(&self, source: Source) -> PathBuf {
		recording_in(&self.dir, source)
	}

	pub(crate) fn discard(&self, source: Source) -> miette::Result<()> {
		discard(self, source)
	}

	pub(crate) fn fetch(
		&self,
		source: Source,
		url: &str,
		runner: &dyn Run,
		client_id: &dyn Fn() -> miette::Result<String>,
	) -> miette::Result<PathBuf> {
		fetch(self, source, url, runner, client_id)
	}

	pub(crate) fn in_cache(root: &Path) -> Self {
		Self::at(root.join(DIR))
	}

	pub(super) fn origin(&self, source: Source) -> PathBuf {
		self.dir.join(source.to_string()).with_extension(ORIGIN)
	}

	pub(super) fn partial(&self, source: Source) -> PathBuf {
		recording_in(&self.dir.join(PARTIAL), source)
	}

	pub(crate) fn prune(&self, clock: &dyn Clock) -> miette::Result<()> {
		prune(self, clock)
	}
}

fn recording_in(dir: &Path, source: Source) -> PathBuf {
	dir.join(source.to_string())
		.with_extension(library::recording::EXT)
}
