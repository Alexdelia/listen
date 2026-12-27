use std::{fs, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::{literal::literal, memory};

const SPILL: &str = "spill";

pub(crate) fn of(dir: &Path) -> miette::Result<duckdb::Connection> {
	let spill = dir.join(SPILL);
	fs::create_dir_all(&spill)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", spill.display()))?;

	duckdb::Connection::open_in_memory()
		.into_diagnostic()
		.map_or_else(Err, |db| configured(db, &spill))
}

fn configured(db: duckdb::Connection, spill: &Path) -> miette::Result<duckdb::Connection> {
	let memory = memory::share(memory::offered(&db));

	db.execute_batch(&format!(
		"
set memory_limit='{limit}';
set temp_directory={spill};
set preserve_insertion_order=false;
",
		limit = memory::limit(memory),
		spill = literal(&spill.to_string_lossy())
	))
	.into_diagnostic()
	.map(|()| db)
}
