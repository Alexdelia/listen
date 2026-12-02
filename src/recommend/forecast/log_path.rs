use std::path::PathBuf;

use super::log;

pub(in crate::recommend) fn log_path() -> miette::Result<PathBuf> {
	log::path()
}
