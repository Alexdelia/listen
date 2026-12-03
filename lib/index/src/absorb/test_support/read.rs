use std::path::Path;

use duckdb::types::FromSql;

use crate::test_support::listen_dump::mbid;

use super::super::super::index::layout::{RECORDING, RECORDING_LISTENER, USER_LISTEN, USER_STAT};

pub(in crate::absorb) fn one<T>(index: &Path, select: &str) -> T
where
	T: FromSql,
{
	let db = duckdb::Connection::open_in_memory().unwrap();
	db.execute_batch(&format!(
		"
create view recording as select * from read_parquet('{index}/{RECORDING}');
create view recording_listener as select * from read_parquet('{index}/{RECORDING_LISTENER}');
create view user_listen as select * from read_parquet('{index}/{USER_LISTEN}/*.parquet');
create view user_stat as select * from read_parquet('{index}/{USER_STAT}');
",
		index = index.display()
	))
	.unwrap();

	db.query_row(select, [], |row| row.get(0)).expect(select)
}

pub(in crate::absorb) fn plays(index: &Path, user: u32, recording: usize) -> i64 {
	one(
		index,
		&format!(
			"select coalesce(sum(ul.plays), 0)::bigint from user_listen ul \
			join recording r using (recording_id) where ul.user_id = {user} \
			and r.mbid = '{mbid}'",
			mbid = mbid(recording)
		),
	)
}

pub(in crate::absorb) fn pooled(index: &Path, recording: usize, of: &str) -> i64 {
	one(
		index,
		&format!(
			"select coalesce(max(l.{of}), 0)::bigint from recording_listener l \
			join recording r using (recording_id) where r.mbid = '{mbid}'",
			mbid = mbid(recording)
		),
	)
}

pub(in crate::absorb) fn recording_id(index: &Path, recording: usize) -> i64 {
	one(
		index,
		&format!(
			"select coalesce(max(recording_id), -1)::bigint from recording \
			where mbid = '{mbid}'",
			mbid = mbid(recording)
		),
	)
}
