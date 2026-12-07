use std::path::{Path, PathBuf};

use super::log;

pub(in crate::recommend) fn log_path(root: &Path) -> PathBuf {
	log::path(root)
}
