use std::{fs, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _};

const COMMENT: &str = "//";
const Q_KEY: &str = "q:";
const Q_END: [char; 2] = [',', ')'];

pub(super) fn q_of(path: &Path, mbid: &str) -> miette::Result<Option<String>> {
	let content = fs::read_to_string(path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {}", path.display()))?;

	Ok(q_in(&content, mbid).map(str::to_owned))
}

pub(super) fn q_in<'content>(content: &'content str, mbid: &str) -> Option<&'content str> {
	let quoted = format!("{:?}", mbid.to_ascii_lowercase());

	content
		.lines()
		.map(str::trim_start)
		.filter(|line| !line.starts_with(COMMENT))
		.find_map(|line| {
			let at = line.to_ascii_lowercase().find(&quoted)?;

			line.get(at..)
				.and_then(|from_mbid| from_mbid.get(quoted.len()..))
				.map(written_q)
		})
}

fn written_q(after_mbid: &str) -> &str {
	after_mbid.split_once(Q_KEY).map_or("", |(_, rest)| {
		rest.split(Q_END).next().unwrap_or_default().trim()
	})
}
