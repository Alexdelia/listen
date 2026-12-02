use std::path::PathBuf;

use listen_cache as cache;

use super::layout::DIR;

pub(crate) fn dir() -> miette::Result<PathBuf> {
	Ok(cache::root()?.join(DIR))
}
