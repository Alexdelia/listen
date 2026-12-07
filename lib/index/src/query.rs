use std::{io::Write, path::Path};

use miette::IntoDiagnostic as _;

use super::{literal::literal, partial};

pub(super) fn copy(
	db: &duckdb::Connection,
	into: &Path,
	select: &str,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()> {
	partial::write(into, keep, err, |partial| {
		db.execute_batch(&format!(
			"
copy ({select}) to {partial} (format parquet, compression zstd);
",
			partial = literal(&partial.to_string_lossy())
		))
		.into_diagnostic()?;

		Ok(())
	})
}

pub(super) fn done(db: &duckdb::Connection, of: &Path) -> bool {
	of.exists() && count(db, of).is_ok()
}

pub(super) fn count(db: &duckdb::Connection, of: &Path) -> miette::Result<u64> {
	let count: i64 = db
		.query_row(
			&format!(
				"select count(*)::bigint from read_parquet({of})",
				of = literal(&of.to_string_lossy())
			),
			[],
			|row| row.get(0),
		)
		.into_diagnostic()?;

	Ok(u64::try_from(count).unwrap_or_default())
}
