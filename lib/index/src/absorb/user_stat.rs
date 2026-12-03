use std::io::Write;

use super::{
	super::{
		board::Board,
		index::{
			self,
			layout::{USER_LISTEN, USER_STAT},
		},
		part, query, user_stat,
	},
	stage::Stage,
	work::{Merge, STAT},
};

pub(super) fn of(
	db: &duckdb::Connection,
	board: &Board<'_, Stage>,
	merge: &Merge,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<u64> {
	let partial = merge.into.join(STAT);

	part::bucketed(
		db,
		board,
		Stage::Stat,
		&partial,
		&|bucket| {
			user_stat::stat(&format!(
				"read_parquet('{listen}')",
				listen = merge
					.into
					.join(USER_LISTEN)
					.join(index::layout::shard(bucket))
					.display()
			))
		},
		keep,
		err,
	)?;

	let into = merge.into.join(USER_STAT);

	part::step(
		db,
		board,
		Stage::UserStat,
		&into,
		&format!(
			"select * from read_parquet('{partial}/*.parquet')",
			partial = partial.display()
		),
		keep,
		err,
	)?;

	query::count(db, &into)
}
