use std::path::{Path, PathBuf};

use listen_cache::text;

use super::location::path;

const SUBDIR: &str = "undeclared";
const EXT: &str = "csv";

pub(in crate::outlier) fn write(
	cache: &Path,
	username: &str,
	content: &str,
) -> miette::Result<PathBuf> {
	let file = path(cache, SUBDIR, username, EXT);
	text::write(&file, content)?;

	Ok(file)
}
