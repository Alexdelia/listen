use std::path::PathBuf;

use miette::{IntoDiagnostic, WrapErr};

use listen_cache as cache;

const DIR: &str = "dump";

pub(crate) fn root() -> miette::Result<PathBuf> {
	let root = cache::root()?.join(DIR);
	std::fs::create_dir_all(&root)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", root.display()))?;

	Ok(root)
}
