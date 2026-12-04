use std::path::PathBuf;

use listen_cache::text;
use miette::IntoDiagnostic as _;
use serde::Serialize;

pub(super) struct Log {
	path: Option<PathBuf>,
}

impl Log {
	pub(super) fn append(&self, entry: &impl Serialize) -> miette::Result<()> {
		self.path.as_ref().map_or(Ok(()), |path| {
			text::append(path, &serde_json::to_string(entry).into_diagnostic()?)
		})
	}

	pub(super) const fn file(path: PathBuf) -> Self {
		Self { path: Some(path) }
	}

	pub(super) const fn off() -> Self {
		Self { path: None }
	}
}
