use crate::recommend::forecast::predict::prepare;

#[test]
fn an_index_without_its_tables_cannot_be_prepared_for_prediction() {
	let db = duckdb::Connection::open_in_memory().unwrap();

	assert!(prepare(&db).is_err());
}
