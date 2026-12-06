use std::{fs, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _, miette};
use ron::ser::{PrettyConfig, to_string_pretty};

use crate::declaration::{Entry, Quality, Source};

pub(super) fn set_q(path: &Path, mbid: Source, quality: Quality) -> miette::Result<()> {
	let content = fs::read_to_string(path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {}", path.display()))?;

	let found = content.lines().enumerate().find_map(|(index, line)| {
		rewrite(line, mbid, quality)
			.transpose()
			.map(|rewritten| (index, rewritten))
	});

	let Some((index, rewritten)) = found else {
		return Err(miette!(
			"cannot set q: {mbid} not found in {path}",
			path = path.to_string_lossy()
		));
	};

	rewritten.map_or_else(Err, |line| {
		fs::write(path, replaced(&content, index, &line))
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot write {}", path.display()))
	})
}

fn replaced(content: &str, index: usize, rewritten: &str) -> String {
	let mut updated = content
		.lines()
		.enumerate()
		.map(|(at, line)| if at == index { rewritten } else { line })
		.collect::<Vec<_>>()
		.join("\n");
	if content.ends_with('\n') {
		updated.push('\n');
	}

	updated
}

pub(super) fn rewrite(
	line: &str,
	mbid: Source,
	quality: Quality,
) -> miette::Result<Option<String>> {
	let trimmed = line.trim();
	let payload = trimmed.strip_suffix(',').unwrap_or(trimmed);

	let Ok(mut entry) = ron::from_str::<Entry>(payload) else {
		return Ok(None);
	};

	if entry.source != mbid {
		return Ok(None);
	}

	entry.quality = quality;

	let indent = line.strip_suffix(line.trim_start()).unwrap_or_default();

	to_string_pretty(&entry, config())
		.into_diagnostic()
		.wrap_err(format!("failed to serialize {mbid}"))
		.map(|body| Some(format!("{indent}{body},")))
}

fn config() -> PrettyConfig {
	PrettyConfig::new()
		.struct_names(false)
		.compact_structs(true)
		.compact_arrays(true)
}
