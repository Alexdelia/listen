use std::{
	fs,
	path::{Path, PathBuf},
};

use miette::{IntoDiagnostic as _, WrapErr as _, miette};

pub(super) const END: &str = "END_TIMESTAMP";
pub(super) const SEQUENCE: &str = "SCHEMA_SEQUENCE";
const SEQUENCE_UNDERSTOOD: &str = "1";
pub(super) const START: &str = "START_TIMESTAMP";

pub(crate) struct Incremental {
	pub dir: PathBuf,
	pub end: String,
	pub name: String,
	pub number: u32,
	pub start: String,
}

pub(super) fn read(dir: &Path, name: &str, number: u32) -> miette::Result<Incremental> {
	let sequence = marker(dir, SEQUENCE)?;

	if sequence != SEQUENCE_UNDERSTOOD {
		return Err(unreadable(name, &sequence));
	}

	Ok(Incremental {
		start: marker(dir, START)?,
		end: marker(dir, END)?,
		name: name.to_owned(),
		number,
		dir: dir.to_path_buf(),
	})
}

fn marker(dir: &Path, of: &str) -> miette::Result<String> {
	let path = dir.join(of);
	let read = fs::read_to_string(&path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {}", path.display()))?;

	Ok(read.trim().to_owned())
}

fn unreadable(name: &str, sequence: &str) -> miette::Report {
	miette!(
		help = "rebuild the index from a full dump of the same schema",
		"{name} is written to schema {sequence}, \
			this reads schema {SEQUENCE_UNDERSTOOD}"
	)
}
