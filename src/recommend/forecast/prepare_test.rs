use crate::{
	declaration::{Entry, Quality},
	recommend::forecast::{
		prepare::prepare,
		test_support::{LOVED, db, fans, mbid},
	},
};

const LIKED_SEED: u32 = 0;
const NEAR_LIKED: u32 = 1;

fn entry(recording: u32, quality: Quality) -> Entry {
	Entry {
		source: mbid(recording),
		quality,
		playlist: Vec::new(),
	}
}

fn count(db: &duckdb::Connection, table: &str) -> i64 {
	db.query_row(&format!("select count(*) from {table}"), [], |row| {
		row.get(0)
	})
	.unwrap()
}

#[test]
fn what_is_declared_and_who_listened_to_it_is_set_up_for_prediction() {
	let db = db(
		&[fans(0..5, LIKED_SEED, LOVED), fans(0..5, NEAR_LIKED, LOVED)].concat(),
		&[],
		&[],
	);

	prepare(&db, &[entry(LIKED_SEED, 3)], false).unwrap();

	assert_eq!(count(&db, "forecast_declared"), 1);
	assert_eq!(count(&db, "forecast_listener"), 5);
}

#[test]
fn an_index_without_its_tables_cannot_be_prepared() {
	let db = duckdb::Connection::open_in_memory().unwrap();

	assert!(prepare(&db, &[entry(LIKED_SEED, 3)], false).is_err());
}
