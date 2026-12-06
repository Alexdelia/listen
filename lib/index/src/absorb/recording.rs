use std::{io::Write, path::PathBuf};

use crate::literal::literal;

use super::{
	super::{board::Board, index::layout::RECORDING, part},
	stage::Stage,
	work::{self, LIBRARY, Merge},
};

pub(super) fn of(
	db: &duckdb::Connection,
	board: &Board<'_, Stage>,
	merge: &Merge,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<PathBuf> {
	let into = merge.into.join(RECORDING);

	part::step(
		db,
		board,
		Stage::Recording,
		&into,
		&format!(
			"
with held as (
	select * from read_parquet({held})
),
top as (
	select coalesce(max(recording_id), 0) as taken from held
),
delta as (
	select distinct mbid from {library}
),
fresh as (
	select d.mbid from delta d anti join held h on h.mbid = d.mbid
)
select h.recording_id, h.mbid
from held h
union all
select
	((select taken from top) + row_number() over (order by f.mbid))::uinteger as recording_id,
	f.mbid
from fresh f
",
			held = literal(&merge.index.join(RECORDING).to_string_lossy()),
			library = work::read(&merge.work, LIBRARY)
		),
		keep,
		err,
	)?;

	Ok(into)
}
