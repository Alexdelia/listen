use miette::IntoDiagnostic as _;

use super::{cohort::Member, index::Index};

pub(super) fn enlist(index: &Index, cohort: &[Vec<Member>]) -> miette::Result<()> {
	index
		.db
		.execute_batch(
			"create or replace temp table cohort (island ubigint, user_id bigint, weight float, liked_seed uinteger);",
		)
		.into_diagnostic()
		.map_or_else(Err, |()| index.db.appender("cohort").into_diagnostic())
		.map_or_else(Err, |mut appender| {
			cohort
				.iter()
				.enumerate()
				.flat_map(|(island, member)| member.iter().map(move |one| (island, one)))
				.try_for_each(|(island, one)| {
					appender.append_row(duckdb::params![
						u64::try_from(island).unwrap_or(u64::MAX),
						one.user,
						one.weight,
						one.liked_seed
					])
				})
				.into_diagnostic()
				.map_or_else(Err, |()| appender.flush().into_diagnostic())
		})
}
