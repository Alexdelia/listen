use std::{fs, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _};

pub fn prepare(path: &Path) -> miette::Result<()> {
	let Some(parent) = path.parent() else {
		return Ok(());
	};

	fs::create_dir_all(parent)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", parent.display()))?;

	Ok(())
}
