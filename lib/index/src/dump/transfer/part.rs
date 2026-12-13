use std::{
	ffi::OsString,
	fs::{self, File, OpenOptions},
	ops::Range,
	path::{Path, PathBuf},
};

use miette::{IntoDiagnostic as _, WrapErr as _};

#[derive(Clone, Debug)]
pub(super) struct Part {
	pub path: PathBuf,
	pub span: Range<u64>,
}

impl Part {
	pub(super) fn len(&self) -> u64 {
		fs::metadata(&self.path).map_or(0, |meta| meta.len())
	}

	pub(super) fn open(&self) -> miette::Result<File> {
		OpenOptions::new()
			.append(true)
			.create(true)
			.open(&self.path)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot open {}", self.path.display()))
	}

	pub(super) fn sync(&self, file: &File) -> miette::Result<()> {
		file.sync_data()
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot sync {}", self.path.display()))
	}

	pub(super) fn truncate(&self, len: u64) -> miette::Result<()> {
		if self.len() == len {
			return Ok(());
		}

		let file = OpenOptions::new()
			.write(true)
			.open(&self.path)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot open {}", self.path.display()))?;

		file.set_len(len)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot truncate {}", self.path.display()))
	}
}
pub(super) fn adopt(archive: &Path, part: &Part) -> miette::Result<u64> {
	if !archive.exists() {
		return Ok(0);
	}

	fs::rename(archive, &part.path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot move {} aside", archive.display()))?;

	let kept = part.len().min(part.span.end);
	part.truncate(kept)?;

	Ok(kept)
}

pub(super) fn beside(archive: &Path, suffix: &str) -> PathBuf {
	let mut name = archive
		.file_name()
		.map_or_else(OsString::new, OsString::from);
	name.push(suffix);

	archive.with_file_name(name)
}

pub(super) fn of(archive: &Path, span_list: &[Range<u64>]) -> Vec<Part> {
	span_list
		.iter()
		.enumerate()
		.map(|(index, span)| Part {
			path: beside(archive, &format!(".part{index}")),
			span: span.clone(),
		})
		.collect()
}
