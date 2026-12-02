use crate::recommend::forecast::pick::picked;

#[test]
fn an_empty_pool_asks_the_index_nothing() {
	let db = duckdb::Connection::open_in_memory().unwrap();

	assert!(picked(&db, Vec::new()).is_ok_and(|pick| pick.is_empty()));
}
