use std::{fs, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use crate::declaration::Quality;

use super::unknown::UNKNOWN;

const LIST_CLOSE: char = ']';

pub(in crate::r#match) fn entry(
	path: &Path,
	mbid: &str,
	quality: Option<Quality>,
) -> miette::Result<()> {
	let content = fs::read_to_string(path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {}", path.display()))?;

	let Some(close) = content.rfind(LIST_CLOSE) else {
		return Err(miette!(
			"cannot append entry: {path} has no closing {LIST_CLOSE}",
			path = path.display()
		));
	};

	let (head, tail) = content.split_at(close);
	let written_q = quality.map_or_else(|| UNKNOWN.to_owned(), |given| given.to_string());
	let line = format!("\t(s: {mbid:?}, q: {written_q}, playlist: []),\n");

	fs::write(path, format!("{head}{line}{tail}"))
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot write {}", path.display()))
}
