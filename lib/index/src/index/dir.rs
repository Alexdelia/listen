use std::path::{Path, PathBuf};

use super::layout::DIR;

pub(crate) fn dir(cache: &Path) -> PathBuf {
	cache.join(DIR)
}
