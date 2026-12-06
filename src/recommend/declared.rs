use std::{collections::HashSet, path::Path};

use miette::IntoDiagnostic as _;

use crate::declaration::{Entry, Source, parse};

pub(super) fn sources(path: &Path) -> miette::Result<HashSet<Source>> {
	Ok(parse::parse(path)?
		.into_iter()
		.map(|declared| declared.source)
		.collect())
}

pub(super) fn seed(entry: &[Entry]) -> Vec<listen_index::Seed> {
	entry
		.iter()
		.map(|declared| listen_index::Seed {
			mbid: declared.source,
			quality: declared.quality,
		})
		.collect()
}

pub(super) fn table(db: &duckdb::Connection, entry: &[Entry]) -> miette::Result<()> {
	let row: Vec<String> = entry
		.iter()
		.map(|declared| format!("('{}', {})", declared.source, declared.quality))
		.collect();
	let insert = if row.is_empty() {
		String::new()
	} else {
		format!("insert into declared values {};", row.join(","))
	};

	db.execute_batch(&format!(
		"create or replace temp table declared (mbid varchar, q utinyint);{insert}"
	))
	.into_diagnostic()
}
