use std::{fs, io::Write, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _};

use super::{
	board::{Board, Planned},
	index::{self, layout::BUCKET},
	query,
};

pub(super) fn step<S>(
	db: &duckdb::Connection,
	board: &Board<'_, S>,
	stage: S,
	into: &Path,
	select: &str,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()>
where
	S: Planned,
{
	board.run(stage, |bar| {
		if !query::done(db, into) {
			query::copy(db, into, select, keep, err)?;
		}

		bar.inc(1);

		Ok(())
	})
}

pub(super) fn bucketed<S>(
	db: &duckdb::Connection,
	board: &Board<'_, S>,
	stage: S,
	into: &Path,
	select: &dyn Fn(u32) -> String,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()>
where
	S: Planned,
{
	fs::create_dir_all(into)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", into.display()))?;

	board.run(stage, |bar| {
		for bucket in 0..BUCKET {
			let shard = into.join(index::layout::shard(bucket));

			if !query::done(db, &shard) {
				query::copy(db, &shard, &select(bucket), keep, err)?;
			}

			bar.inc(1);
		}

		Ok(())
	})
}
