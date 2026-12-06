use std::{io::Write, path::Path};

use crate::literal::literal;

use super::{
	super::{
		board::Board,
		index::{
			self,
			layout::{BUCKET, USER_LISTEN, USER_STAT},
		},
		part, play, query,
	},
	stage::Stage,
	work::{self, LIBRARY, Merge},
};

pub(super) fn of(
	db: &duckdb::Connection,
	board: &Board<'_, Stage>,
	merge: &Merge,
	recording: &Path,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<u64> {
	let into = merge.into.join(USER_LISTEN);

	part::bucketed(
		db,
		board,
		Stage::Listen,
		&into,
		&|bucket| merged(merge, recording, bucket),
		keep,
		err,
	)?;

	query::count(db, &into.join("*.parquet"))
}

fn merged(merge: &Merge, recording: &Path, bucket: u32) -> String {
	let shard = merge
		.index
		.join(USER_LISTEN)
		.join(index::layout::shard(bucket));

	format!(
		"
with delta as (
	select l.user_id, r.recording_id, sum(l.plays)::ubigint as plays
	from {library} l
	join read_parquet({recording}) r on r.mbid = l.mbid
	semi join read_parquet({pool}) u on u.user_id = l.user_id
	where l.user_id % {BUCKET} = {bucket}
	group by 1, 2
),
held as (
	select * from read_parquet({shard})
)
select
	coalesce(h.user_id, d.user_id)::uinteger as user_id,
	coalesce(h.recording_id, d.recording_id)::uinteger as recording_id,
	{plays} as plays
from held h
full outer join delta d on d.user_id = h.user_id and d.recording_id = h.recording_id
",
		library = work::read(&merge.work, LIBRARY),
		recording = literal(&recording.to_string_lossy()),
		pool = literal(&merge.index.join(USER_STAT).to_string_lossy()),
		shard = literal(&shard.to_string_lossy()),
		plays = summed("coalesce(h.plays, 0)", "coalesce(d.plays, 0)")
	)
}

pub(super) fn summed(held: &str, delta: &str) -> String {
	format!(
		"least({held}::ubigint + {delta}::ubigint, {ceiling})::usmallint",
		ceiling = play::CEILING
	)
}
