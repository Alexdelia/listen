use std::{fs, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _};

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
			.map_or_else(String::new, |name| name.to_string_lossy().into_owned())
	})
}

pub(super) fn timestamp(dir: &Path) -> Option<String> {
	fs::read_to_string(dir.join(STAMP))
		.ok()
		.map(|stamp| stamp.trim().to_owned())
}

fn holds_parquet(dir: &Path) -> miette::Result<bool> {
	if !dir.is_dir() {
		return Ok(false);
	}

	let cannot_list = || format!("cannot list {}", dir.display());

	fs::read_dir(dir)
		.into_diagnostic()
		.wrap_err_with(cannot_list)
		.and_then(|listing| {
			listing
				.map(|entry| entry.map(|read| is_parquet(&read.path())))
				.find(|parquet| !matches!(parquet, Ok(false)))
				.transpose()
				.into_diagnostic()
				.wrap_err_with(cannot_list)
		})
		.map(|found| found.is_some())
}

fn is_parquet(path: &Path) -> bool {
	path.extension().is_some_and(|ext| ext == "parquet")
}
