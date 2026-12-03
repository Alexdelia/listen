use std::{
	fs,
	path::{Path, PathBuf},
};

use indicatif::ProgressBar;
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use super::{pending::Pending, url::EXT};

const UNPACKED: &str = "incremental";

pub(super) fn unpack(root: &Path, pending: &Pending, bar: &ProgressBar) -> miette::Result<PathBuf> {
	let tar = root.join(&pending.archive);
	let file = fs::File::open(&tar)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot open {}", tar.display()))?;

	tar::Archive::new(bar.wrap_read(file))
		.unpack(root)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot unpack {}", tar.display()))?;

	let inner = root.join(stem(&pending.archive));
	if !inner.is_dir() {
		return Err(shapeless(&pending.archive));
	}

	let dir = root.join(UNPACKED);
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

pub(super) fn stem(archive: &str) -> &str {
	archive.strip_suffix(EXT).unwrap_or(archive)
}

fn shapeless(archive: &str) -> miette::Report {
	miette!("{archive} held no dump directory")
}
