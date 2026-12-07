use std::path::Path;

use listen_cache::json;

use super::{super::fetch::ListenCount, location::path};

const SUBDIR: &str = "listen";

pub(in crate::outlier) fn read(
	cache: &Path,
	username: &str,
) -> miette::Result<Option<ListenCount>> {
	json::read(&path(cache, SUBDIR, username, json::EXT))
}

pub(in crate::outlier) fn write(
	cache: &Path,
	username: &str,
	listen: &ListenCount,
) -> miette::Result<()> {
	json::write(&path(cache, SUBDIR, username, json::EXT), listen)
}
