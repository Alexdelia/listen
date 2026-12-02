use std::{fs, path::Path};

use miette::{IntoDiagnostic, WrapErr};

use super::unpacked::{LISTEN, Listen};

pub(super) const STAMP: &str = "TIMESTAMP";

pub(crate) fn find(root: &Path) -> miette::Result<Option<Listen>> {
	let dir = root.join(LISTEN);

	if !holds_parquet(&dir)? {
		return Ok(None);
	}

	Ok(Some(Listen {
		name: name_of(&dir),
		dir,
	}))
}

pub(super) fn name_of(dir: &Path) -> String {
	timestamp(dir).unwrap_or_else(|| {
		dir.file_name()
			.map(|name| name.to_string_lossy().to_string())
			.unwrap_or_default()
	})
}

pub(super) fn timestamp(dir: &Path) -> Option<String> {
	fs::read_to_string(dir.join(STAMP))
		.ok()
		.map(|stamp| stamp.trim().to_string())
}

fn holds_parquet(dir: &Path) -> miette::Result<bool> {
	if !dir.is_dir() {
		return Ok(false);
	}

	for entry in fs::read_dir(dir)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot list {}", dir.display()))?
	{
		let entry = entry
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot list {}", dir.display()))?;
		if entry.path().extension().is_some_and(|ext| ext == "parquet") {
			return Ok(true);
		}
	}

	Ok(false)
}
