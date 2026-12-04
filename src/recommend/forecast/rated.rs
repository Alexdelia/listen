use std::{collections::HashSet, path::PathBuf};

use listen_cache::text;
use serde::Deserialize;

use crate::declaration::{Entry, Q, Source};

#[derive(Deserialize)]
struct Shown {
	mbid: Source,
}

pub(super) fn of(entry: &[Entry], log: &[PathBuf]) -> miette::Result<Vec<(Source, Q)>> {
	let mut seen = HashSet::new();

	for path in log {
		let Some(content) = text::read(path)? else {
			continue;
		};

		seen.extend(
			content
				.lines()
				.filter_map(|line| serde_json::from_str::<Shown>(line).ok())
				.map(|shown| shown.mbid),
		);
	}

	Ok(entry
		.iter()
		.filter(|declared| seen.contains(&declared.s))
		.map(|declared| (declared.s, declared.q))
		.collect())
}
