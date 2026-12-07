use std::fs;

use crate::{index::session::of, test_support::scratch};

#[test]
fn a_session_spills_into_a_directory_of_the_index() {
	let dir = scratch::of("session", "spill");

	let db = of(&dir).unwrap();

	let temp: String = db
		.query_row("select current_setting('temp_directory')", [], |row| {
			row.get(0)
		})
		.unwrap();
	assert_eq!(temp, dir.join("spill").display().to_string());
	assert!(dir.join("spill").is_dir());
}

#[test]
fn a_session_does_not_keep_the_order_the_rows_were_inserted_in() {
	let dir = scratch::of("session", "order");

	let db = of(&dir).unwrap();

	let preserved: bool = db
		.query_row(
			"select current_setting('preserve_insertion_order')::boolean",
			[],
			|row| row.get(0),
		)
		.unwrap();
	assert!(!preserved);
}

#[test]
fn a_spill_directory_that_cannot_be_created_names_the_path() {
	let dir = scratch::of("session", "blocked");
	fs::write(dir.join("spill"), "a file").unwrap();

	let error = of(&dir).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", dir.join("spill").display())
	);
}

#[test]
fn a_spill_path_holding_a_quote_is_read_back_exactly() {
	let dir = scratch::of("session", "it's quoted");

	let db = of(&dir).unwrap();

	let temp: String = db
		.query_row("select current_setting('temp_directory')", [], |row| {
			row.get(0)
		})
		.unwrap();
	assert_eq!(temp, dir.join("spill").display().to_string());
}
