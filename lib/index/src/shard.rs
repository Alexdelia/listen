use std::{fs, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use crate::literal::literal;

pub(super) struct Shard {
	pub bytes: u64,
	pub path: Vec<String>,
}

pub(super) fn of(dump: &Path) -> miette::Result<Shard> {
	held(dump)?.ok_or_else(|| miette!("no parquet shard under {}", dump.display()))
}

pub(super) fn held(dump: &Path) -> miette::Result<Option<Shard>> {
	let read = fs::read_dir(dump)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot list {}", dump.display()))?;

	let mut found: Vec<(String, u64)> = read
		.filter_map(Result::ok)
		.map(|entry| entry.path())
		.filter(|path| path.extension().is_some_and(|ext| ext == "parquet"))
		.map(|path| {
			let bytes = fs::metadata(&path).map_or(0, |meta| meta.len());

			(path.to_string_lossy().into_owned(), bytes)
		})
		.collect();

	if found.is_empty() {
		return Ok(None);
	}

	found.sort();

	Ok(Some(Shard {
		bytes: found.iter().map(|&(_, bytes)| bytes).sum(),
		path: found.into_iter().map(|(path, _)| path).collect(),
	}))
}

pub(super) fn quoted(shard: &[String]) -> String {
	format!(
		"[{}]",
		shard
			.iter()
			.map(|path| literal(path))
			.collect::<Vec<_>>()
			.join(",")
	)
}
