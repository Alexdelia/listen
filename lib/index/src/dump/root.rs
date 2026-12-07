use std::{
	fs,
	path::{Path, PathBuf},
};

use miette::{IntoDiagnostic as _, WrapErr as _};

const DIR: &str = "dump";

pub(crate) fn root(cache: &Path) -> miette::Result<PathBuf> {
	let root = cache.join(DIR);
	fs::create_dir_all(&root)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", root.display()))?;

	Ok(root)
}
