use std::path::Path;

pub(in crate::dump) fn edge_count(parquet: &Path) -> i64 {
	let db = duckdb::Connection::open_in_memory().unwrap();

	db.query_row(
		&format!("select count(*) from read_parquet('{}')", parquet.display()),
		[],
		|row| row.get(0),
	)
	.unwrap()
}
