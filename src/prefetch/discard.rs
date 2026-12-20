use std::{ffi::OsStr, path::Path};

use crate::{declaration::Source, library::file::listed};

use super::{Prefetch, removal::remove_if_present, store::PARTIAL};

pub(super) fn discard(prefetch: &Prefetch, source: Source) -> miette::Result<()> {
	let prefix = format!("{source}.");

	discard_in(&prefetch.dir, &prefix)?;
	discard_in(&prefetch.dir.join(PARTIAL), &prefix)
}

fn discard_in(dir: &Path, prefix: &str) -> miette::Result<()> {
	if !dir.is_dir() {
		return Ok(());
	}

	for path in listed(dir)? {
		let named = path
			.file_name()
			.and_then(OsStr::to_str)
			.is_some_and(|name| name.starts_with(prefix));
		if named {
			remove_if_present(&path)?;
		}
	}

	Ok(())
}
