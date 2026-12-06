use std::{
	ffi::OsStr,
	fs,
	path::{Path, PathBuf},
};

use miette::{IntoDiagnostic as _, WrapErr as _};

pub(super) struct Named {
	pub path: PathBuf,
	pub stem: String,
}

pub(crate) fn listed(dir: &Path) -> miette::Result<Vec<PathBuf>> {
	fs::read_dir(dir)
		.and_then(|entry_list| {
			entry_list
				.map(|entry| entry.map(|found| found.path()))
				.collect()
		})
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot list {}", dir.display()))
}

pub(super) fn with_extension(dir: &Path, ext: &str) -> miette::Result<Vec<Named>> {
	Ok(listed(dir)?
		.into_iter()
		.filter(|path| path.is_file() && path.extension().and_then(OsStr::to_str) == Some(ext))
		.map(|path| {
			let stem = path
				.file_stem()
				.unwrap_or_default()
				.to_string_lossy()
				.into_owned();
			Named { path, stem }
		})
		.collect())
}
