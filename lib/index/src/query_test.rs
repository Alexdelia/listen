use std::{fs, path::PathBuf};

use crate::{
	query::{copy, count, done},
	test_support::scratch,
};

fn fixture(name: &str) -> (duckdb::Connection, PathBuf) {
	let work = scratch::of("query", name);
	let db = duckdb::Connection::open_in_memory().unwrap();

	(db, work)
}

#[test]
fn a_copy_lands_under_its_final_name() {
	let (db, work) = fixture("copy");
	let into = work.join("out.parquet");

	copy(&db, &into, "select 1 as one", false, &mut Vec::new()).unwrap();

	assert!(into.exists());
	assert_eq!(count(&db, &into).unwrap(), 1);
	fs::remove_dir_all(&work).unwrap();
}

#[test]
fn a_copy_leaves_no_half_written_file_behind() {
	let (db, work) = fixture("atomic");
	let into = work.join("out.parquet");

	copy(&db, &into, "select 1 as one", false, &mut Vec::new()).unwrap();

	let left: Vec<PathBuf> = fs::read_dir(&work)
		.into_iter()
		.flatten()
		.filter_map(Result::ok)
		.map(|entry| entry.path())
		.collect();

	assert_eq!(
		left,
		vec![into],
		"a partial parquet must never survive a finished copy"
	);
	fs::remove_dir_all(&work).unwrap();
}

#[test]
fn a_finished_copy_counts_as_done() {
	let (db, work) = fixture("done");
	let into = work.join("out.parquet");
	copy(&db, &into, "select 1 as one", false, &mut Vec::new()).unwrap();

	assert!(done(&db, &into));
	fs::remove_dir_all(&work).unwrap();
}

#[test]
fn a_truncated_parquet_is_not_done_so_a_resume_rebuilds_it() {
	let (db, work) = fixture("truncated");
	let empty = work.join("empty.parquet");
	let garbage = work.join("garbage.parquet");
	fs::write(&empty, b"").unwrap();
	fs::write(&garbage, b"not a parquet footer").unwrap();

	assert!(
		!done(&db, &empty),
		"an interrupted write must not look finished"
	);
	assert!(!done(&db, &garbage));
	fs::remove_dir_all(&work).unwrap();
}

#[test]
fn a_missing_file_is_not_done() {
	let (db, work) = fixture("absent");

	assert!(!done(&db, &work.join("nothing.parquet")));
	fs::remove_dir_all(&work).unwrap();
}

#[test]
fn a_failed_copy_never_publishes_the_final_name() {
	let (db, work) = fixture("failed");
	let into = work.join("out.parquet");

	let failed = copy(
		&db,
		&into,
		"select nonexistent_column",
		false,
		&mut Vec::new(),
	)
	.unwrap_err();

	assert!(
		failed.to_string().contains("nonexistent_column"),
		"{failed}"
	);
	assert!(
		!into.exists(),
		"a name that exists is taken as finished work, so it must not appear on failure"
	);
	fs::remove_dir_all(&work).unwrap();
}
