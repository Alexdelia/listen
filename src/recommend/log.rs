use std::path::PathBuf;

use listen_cache::text;
use miette::IntoDiagnostic;
use serde::Serialize;

pub(super) enum Log {
	File(PathBuf),
	Off,
}

impl Log {
	pub(super) fn append(&self, entry: &impl Serialize) -> miette::Result<()> {
		match self {
			Self::File(path) => {
				text::append(path, &serde_json::to_string(entry).into_diagnostic()?)
			}
			Self::Off => Ok(()),
		}
	}
}
