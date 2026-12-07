use std::{fs, path::Path};

use crate::{
	index::{
		layout::{RECORDING_LISTENER, USER_LISTEN, shard},
		test_support::scanned,
	},
	recording_listener::{counted, derive},
	test_support::{refusing::Refusing, said::said, scratch},
};

const REPEATED: u32 = 7;
const BRUSHED: u32 = 9;
const LISTEN_LIST: [(u32, u32, u32); 3] = [(1, REPEATED, 200), (2, REPEATED, 1), (3, BRUSHED, 4)];

fn count(dir: &Path, recording: u32, of: &str) -> i64 {
	let db = duckdb::Connection::open_in_memory().unwrap();

	db.query_row(
		&format!(
			"select {of}::bigint from ({count}) where recording_id = {recording}",
			count = counted(dir)
		),
		[],
		|row| row.get(0),
	)
	.unwrap()
}

fn stored(dir: &Path, recording: u32, of: &str) -> i64 {
	let db = duckdb::Connection::open_in_memory().unwrap();

	db.query_row(
		&format!(
			"select {of}::bigint from read_parquet('{file}') where recording_id = {recording}",
			file = dir.join(RECORDING_LISTENER).display()
		),
		[],
		|row| row.get(0),
	)
	.unwrap()
}

#[test]
fn a_listener_playing_a_recording_once_counts_as_much_as_one_repeating_it_forever() {
	let dir = scratch::of("listener", "repeat");
	scanned(&dir, &LISTEN_LIST);

	assert_eq!(count(&dir, REPEATED, "listener"), 2);
	assert_eq!(count(&dir, BRUSHED, "listener"), 1);
	assert_eq!(count(&dir, REPEATED, "plays"), 201);
}

#[test]
fn an_index_predating_the_listener_count_counts_from_the_listen_it_holds() {
	let dir = scratch::of("listener", "derive");
	scanned(&dir, &LISTEN_LIST);
	let mut err = Vec::new();

	derive(&dir, false, &mut err).unwrap();

	assert_eq!(stored(&dir, REPEATED, "listener"), 2);
	assert_eq!(stored(&dir, REPEATED, "plays"), 201);
	assert_eq!(
		said(&err),
		"index predates the listener count, counted from the listen it holds\n"
	);
}

#[test]
fn an_index_already_counting_its_listeners_is_left_as_it_is() {
	let dir = scratch::of("listener", "counted");
	scanned(&dir, &LISTEN_LIST);
	fs::write(dir.join(RECORDING_LISTENER), "counted").unwrap();
	let mut err = Vec::new();

	derive(&dir, false, &mut err).unwrap();

	assert_eq!(
		fs::read_to_string(dir.join(RECORDING_LISTENER)).unwrap(),
		"counted"
	);
	assert_eq!(said(&err), "");
}

#[test]
fn a_directory_that_is_no_index_is_left_as_it_is() {
	let dir = scratch::of("listener", "bare");
	let mut err = Vec::new();

	derive(&dir, false, &mut err).unwrap();

	assert!(!dir.join(RECORDING_LISTENER).exists());
	assert_eq!(said(&err), "");
}

#[test]
fn a_notice_the_writer_refuses_stops_the_derivation_before_it_writes() {
	let dir = scratch::of("listener", "refused");
	scanned(&dir, &LISTEN_LIST);

	let error = derive(
		&dir,
		false,
		&mut Refusing::to_say("predates the listener count"),
	)
	.unwrap_err();

	assert_eq!(
		error.to_string(),
		"refused to say predates the listener count"
	);
	assert!(!dir.join(RECORDING_LISTENER).exists());
}

#[test]
fn an_index_whose_session_cannot_spill_is_not_derived() {
	let dir = scratch::of("listener", "unspillable");
	scanned(&dir, &LISTEN_LIST);
	fs::write(dir.join("spill"), "a file").unwrap();

	let error = derive(&dir, false, &mut Vec::new()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", dir.join("spill").display())
	);
}

#[test]
fn listens_that_cannot_be_read_leave_the_index_without_its_listener_count() {
	let dir = scratch::of("listener", "corrupt");
	scanned(&dir, &LISTEN_LIST);
	fs::write(dir.join(USER_LISTEN).join(shard(3)), "not parquet").unwrap();

	drop(derive(&dir, false, &mut Vec::new()).unwrap_err());

	assert!(!dir.join(RECORDING_LISTENER).exists());
}
