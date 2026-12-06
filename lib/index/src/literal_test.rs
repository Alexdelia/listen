use crate::literal::literal;

#[test]
fn a_text_without_a_quote_is_only_wrapped_in_quotes() {
	assert_eq!(literal("/cache/index/spill"), "'/cache/index/spill'");
}

#[test]
fn every_quote_in_a_text_is_doubled() {
	assert_eq!(literal("/home/o'brien/it's"), "'/home/o''brien/it''s'");
}

#[test]
fn an_empty_text_is_an_empty_literal() {
	assert_eq!(literal(""), "''");
}

#[test]
fn a_literal_reads_back_as_the_text_it_was_made_of() {
	let text = "/home/o'brien/''/spill";
	let db = duckdb::Connection::open_in_memory().unwrap();

	let read: String = db
		.query_row(&format!("select {}", literal(text)), [], |row| row.get(0))
		.unwrap();

	assert_eq!(read, text);
}
