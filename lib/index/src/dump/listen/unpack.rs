use std::{
	fs,
	path::{Path, PathBuf},
};

use indicatif::ProgressBar;
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use super::{find::timestamp, unpacked::LISTEN};

pub(super) fn unpack(tar: &Path, root: &Path, bar: &ProgressBar) -> miette::Result<PathBuf> {
	let file = fs::File::open(tar)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot open {}", tar.display()))?;

	tar::Archive::new(bar.wrap_read(file))
		.unpack(root)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot unpack {}", tar.display()))?;

	let dir = root.join(LISTEN);
	let inner = fs::read_dir(root)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot list {}", root.display()))?
		.filter_map(Result::ok)
		.map(|entry| entry.path())
		.filter(|path| path.is_dir() && *path != dir)
		.filter_map(|path| Some((timestamp(&path)?, path)))
		.max()
		.map(|(_, path)| path)
		.ok_or_else(|| miette!("the listen archive held no dump directory"))?;

	if dir.exists() {
		fs::remove_dir_all(&dir)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot remove {}", dir.display()))?;
	}
	fs::rename(&inner, &dir)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot move into {}", dir.display()))?;

	Ok(dir)
}
