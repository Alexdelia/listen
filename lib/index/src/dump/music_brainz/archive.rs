use std::path::{Path, PathBuf};

pub(super) const NAME: &str = "mbdump.tar.bz2";

pub(super) fn path(root: &Path) -> PathBuf {
	root.join(NAME)
}
