use std::{fs, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::literal::literal;

const MEMORY_LIMIT: &str = "4GB";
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
	db.execute_batch(&format!(
		"
set memory_limit='{MEMORY_LIMIT}';
set temp_directory={spill};
set preserve_insertion_order=false;
",
		spill = literal(&spill.to_string_lossy())
	))
	.into_diagnostic()
	.map(|()| db)
}
