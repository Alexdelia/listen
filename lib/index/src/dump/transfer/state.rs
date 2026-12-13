use std::{
	fs,
	path::{Path, PathBuf},
};

use listen_cache::json;
use miette::{IntoDiagnostic as _, WrapErr as _};
use serde::{Deserialize, Serialize};

use super::{part, plan};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(super) struct Saved {
	pub end: u64,
	pub start: u64,
	pub synced: u64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(super) struct State {
	pub part_list: Vec<Saved>,
	pub size: u64,
	pub url: String,
}

impl State {
	pub(super) fn matches(&self, url: &str, size: u64) -> bool {
		self.url == url && self.size == size
	}

	pub(super) fn new(url: &str, size: u64, shape: plan::Shape) -> Self {
		Self {
			part_list: plan::split(size, shape)
				.into_iter()
				.map(|span| Saved {
					end: span.end,
					start: span.start,
					synced: 0,
				})
				.collect(),
			size,
			url: url.to_owned(),
		}
	}
}

pub(super) fn load(path: &Path) -> miette::Result<Option<State>> {
	json::read(path)
}

pub(super) fn path(archive: &Path) -> PathBuf {
	part::beside(archive, ".parts.json")
}

pub(super) fn save(path: &Path, state: &State) -> miette::Result<()> {
	let temp = part::beside(path, ".tmp");

	json::write(&temp, state)?;
	fs::rename(&temp, path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot write {}", path.display()))
}
