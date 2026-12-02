use std::{fs, path::Path};

use miette::{IntoDiagnostic, WrapErr, miette};

use crate::declaration::Q;

use super::unknown::UNKNOWN;

const LIST_CLOSE: char = ']';

pub(in crate::r#match) fn entry(path: &Path, mbid: &str, q: Option<Q>) -> miette::Result<()> {
	let content = fs::read_to_string(path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {}", path.display()))?;

	let Some(close) = content.rfind(LIST_CLOSE) else {
		return Err(miette!(
			"cannot append entry: {path} has no closing {LIST_CLOSE}",
			path = path.display()
		));
	};

	let q = q.map_or_else(|| UNKNOWN.to_string(), |q| q.to_string());
	let entry = format!("\t(s: {mbid:?}, q: {q}, playlist: []),\n");
	let content = format!(
		"{head}{entry}{tail}",
		head = &content[..close],
		tail = &content[close..]
	);

	fs::write(path, content)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot write {}", path.display()))?;

	Ok(())
}
