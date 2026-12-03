use std::{fs, path::Path};

pub(super) fn shard(into: &Path, row: &[String]) {
	fs::create_dir_all(into).unwrap();

	let db = duckdb::Connection::open_in_memory().unwrap();
	db.execute_batch(&format!(
		"copy (select * from (values {row}) as t(user_id, recording_mbid, artist_credit_mbids)) \
		to '{into}/0.parquet' (format parquet);",
		row = row.join(","),
		into = into.display()
	))
	.unwrap();
}
