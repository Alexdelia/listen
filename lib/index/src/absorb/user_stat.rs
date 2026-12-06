use std::io::Write;

use crate::literal::literal;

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
			let listen = merge
				.into
				.join(USER_LISTEN)
				.join(index::layout::shard(bucket));

			user_stat::stat(&format!(
				"read_parquet({listen})",
				listen = literal(&listen.to_string_lossy())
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
			"select * from read_parquet({partial})",
			partial = literal(&format!("{}/*.parquet", partial.display()))
		),
		keep,
		err,
	)?;

	query::count(db, &into)
}
