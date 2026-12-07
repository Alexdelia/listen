use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use listen_cache::json;

const SUBDIR: &str = "listener";

#[derive(Deserialize, Serialize)]
pub(crate) struct Named {
	pub id: Option<u32>,
	#[serde(default)]
	pub reach: Option<u64>,
}

pub(crate) fn read(cache: &Path, username: &str) -> miette::Result<Option<Named>> {
	json::read(&path(cache, username))
}

pub(crate) fn write(cache: &Path, username: &str, named: &Named) -> miette::Result<()> {
	json::write(&path(cache, username), named)
}

fn path(cache: &Path, username: &str) -> PathBuf {
	cache.join(SUBDIR).join(username).with_extension(json::EXT)
}
