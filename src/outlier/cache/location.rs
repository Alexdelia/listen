use std::path::{Path, PathBuf};

pub(super) fn path(cache: &Path, subdir: &str, name: &str, ext: &str) -> PathBuf {
	cache.join(subdir).join(name).with_extension(ext)
}
