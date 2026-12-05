use std::{
	collections::HashMap,
	fs,
	io::Write,
	path::{Path, PathBuf},
};

use console::style;
use listen_cache::json;
use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::declaration::{Source, value::Value};

const FILE: &str = "rating";

pub(super) type Submitted = HashMap<Source, Value>;

pub(super) fn read(root: &Path, err: &mut dyn Write) -> miette::Result<Submitted> {
	let path = path(root);

	if !path.exists() {
		return Ok(Submitted::new());
	}

	let content = fs::read_to_string(&path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {}", path.display()))?;

	serde_json::from_str(&content).or_else(|error| corrupt(err, &path, &error))
}

fn corrupt(
	err: &mut dyn Write,
	path: &Path,
	error: &serde_json::Error,
) -> miette::Result<Submitted> {
	writeln!(
		err,
		"{}{}{}\n{error}",
		style("corrupt rating cache ").yellow(),
		style(&path.to_string_lossy()).bold().yellow(),
		style(", treating as empty").yellow()
	)
	.into_diagnostic()?;

	Ok(Submitted::new())
}

pub(super) fn write(root: &Path, submitted: &Submitted) -> miette::Result<()> {
	json::write(&path(root), submitted)
}

fn path(root: &Path) -> PathBuf {
	root.join(FILE).with_extension(json::EXT)
}
