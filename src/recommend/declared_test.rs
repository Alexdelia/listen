use duckdb::Connection;

use crate::{
	declaration::{Entry, Source},
	recommend::{
		declared::{seed, sources, table},
		test_support::Ground,
	},
};

const FIRST: &str = "5ecaf4e8-c19d-4756-b697-20b8478b0c8c";
const SECOND: &str = "aaaaaaaa-c19d-4756-b697-20b8478b0c8c";

fn entry(mbid: &str, quality: u8) -> Entry {
	Entry {
		playlist: Vec::new(),
		quality,
		source: mbid.parse().unwrap(),
	}
}

#[test]
fn the_sources_are_what_the_declaration_declares() {
	let ground = Ground::new("declared_sources");
	ground.declare(&format!(
		"[(s: \"{FIRST}\", q: 2, playlist: []), (s: \"{SECOND}\", q: 3, playlist: [])]"
	));

	let declared = sources(ground.declaration()).unwrap();

	assert_eq!(declared.len(), 2);
	assert!(declared.contains(&FIRST.parse::<Source>().unwrap()));
	assert!(declared.contains(&SECOND.parse::<Source>().unwrap()));
}

#[test]
fn a_declaration_that_cannot_be_read_declares_no_sources() {
	let ground = Ground::new("declared_missing");

	let error = sources(&ground.scratch().join("missing.ron")).unwrap_err();

	assert!(error.to_string().starts_with("cannot read "), "{error}");
}

#[test]
fn a_seed_carries_the_mbid_and_the_quality_of_each_entry() {
	let seed = seed(&[entry(FIRST, 2), entry(SECOND, 4)]);

	assert_eq!(
		seed.iter()
			.map(|each| (each.mbid.to_string(), each.quality))
			.collect::<Vec<_>>(),
		vec![(FIRST.to_owned(), 2), (SECOND.to_owned(), 4)]
	);
}

#[test]
fn the_declared_table_holds_one_row_per_entry() {
	let db = Connection::open_in_memory().unwrap();

	table(&db, &[entry(FIRST, 2), entry(SECOND, 4)]).unwrap();

	let row: Vec<(String, u8)> = db
		.prepare("select mbid, q from declared order by mbid")
		.unwrap()
		.query_map([], |row| Ok((row.get(0).unwrap(), row.get(1).unwrap())))
		.unwrap()
		.collect::<Result<_, _>>()
		.unwrap();
	assert_eq!(row, vec![(FIRST.to_owned(), 2), (SECOND.to_owned(), 4)]);
}

#[test]
fn the_declared_table_is_replaced_by_the_next_declaration() {
	let db = Connection::open_in_memory().unwrap();
	table(&db, &[entry(FIRST, 2)]).unwrap();

	table(&db, &[entry(SECOND, 4)]).unwrap();

	let count: u64 = db
		.query_row("select count(*) from declared", [], |row| row.get(0))
		.unwrap();
	assert_eq!(count, 1);
}

#[test]
fn a_connection_that_holds_a_declared_view_cannot_get_the_table() {
	let db = Connection::open_in_memory().unwrap();
	db.execute_batch("create temp view declared as select 1 as value;")
		.unwrap();

	assert!(table(&db, &[entry(FIRST, 2)]).is_err());
}

#[test]
fn no_entry_leaves_the_declared_table_empty() {
	let db = Connection::open_in_memory().unwrap();

	table(&db, &[]).unwrap();

	let count: u64 = db
		.query_row("select count(*) from declared", [], |row| row.get(0))
		.unwrap();
	assert_eq!(count, 0);
}
