use crate::memory::{GIB, MIB, offered, parse};

#[test]
fn duckdb_says_what_it_would_take_and_it_reads_back_in_bytes() {
	assert_eq!(parse("12.4 GiB"), Some(13_314_398_617));
	assert_eq!(parse("9.3 GiB"), Some(9_985_798_963));
	assert_eq!(parse("512.0 MiB"), Some(512 * MIB));
	assert_eq!(parse("1024 KiB"), Some(MIB));
}

#[test]
fn a_limit_without_a_unit_is_not_a_size() {
	assert_eq!(parse("-1"), None);
	assert_eq!(parse(""), None);
	assert_eq!(parse("12.4 parsecs"), None);
}

#[test]
fn a_size_a_unit_leaves_unnamed_is_not_a_size() {
	assert_eq!(parse("..5 GiB"), None);
	assert_eq!(parse("1..5 GiB"), None);
}

#[test]
fn every_unit_duckdb_may_name_reads_back_in_bytes() {
	assert_eq!(parse("7 B"), Some(7));
	assert_eq!(parse("7 bytes"), Some(7));
	assert_eq!(parse("2 GiB"), Some(2 * GIB));
	assert_eq!(parse("2 TiB"), Some(2 * 1024 * GIB));
}

#[test]
fn the_memory_duckdb_would_take_is_read_off_the_connection() {
	let db = duckdb::Connection::open_in_memory().unwrap();
	db.execute_batch("set memory_limit='1GiB'").unwrap();

	let offered = offered(&db);

	assert!(offered > 900 * MIB && offered <= GIB, "{offered}");
}
