use std::{collections::HashSet, path::Path};

use listen_cache::text;

use crate::declaration::Source;

const FILE: &str = "declined";

pub(super) fn load(cache: &Path) -> miette::Result<HashSet<Source>> {
	let Some(content) = text::read(&cache.join(FILE))? else {
		return Ok(HashSet::new());
	};

	Ok(content
		.lines()
		.filter_map(|line| line.trim().parse().ok())
		.collect())
}

pub(super) fn add(cache: &Path, mbid: Source) -> miette::Result<()> {
	text::append(&cache.join(FILE), &mbid.to_string())
}
