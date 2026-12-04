use std::path::Path;

use listen_cache::json;

use super::{super::dump::Held, location::path};

const SUBDIR: &str = "own";

pub(in crate::outlier) fn read(cache: &Path, username: &str) -> miette::Result<Option<Held>> {
	json::read(&path(cache, SUBDIR, username, json::EXT))
}

pub(in crate::outlier) fn write(cache: &Path, username: &str, held: &Held) -> miette::Result<()> {
	json::write(&path(cache, SUBDIR, username, json::EXT), held)
}
