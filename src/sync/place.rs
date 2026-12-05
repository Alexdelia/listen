use std::path::{Path, PathBuf};

use super::filter::LibraryDir;

pub(super) struct Place<'place> {
	pub cache: &'place dyn Fn() -> miette::Result<PathBuf>,
	pub declaration: &'place Path,
	pub library: LibraryDir<'place>,
}
