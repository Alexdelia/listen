use std::{fs, path::Path};

use crate::{
	index::{
		layout::{USER_LISTEN, USER_STAT, shard},
		test_support::scanned,
	},
	test_support::{refusing::Refusing, said::said, scratch},
	user_stat::derive,
};

const LISTEN_LIST: [(u32, u32, u32); 3] = [(1, 10, 200), (1, 11, 1), (2, 10, 4)];

fn recording_of(dir: &Path, user: u32) -> i64 {
	let db = duckdb::Connection::open_in_memory().unwrap();

	db.query_row(
		&format!(
			"select recording::bigint from read_parquet('{file}') where user_id = {user}",
			file = dir.join(USER_STAT).display()
		),
		[],
		|row| row.get(0),
	)
	.unwrap()
}

#[test]
fn an_index_predating_the_listener_stat_derives_it_from_the_listen_it_holds() {
	let dir = scratch::of("user_stat", "derive");
	scanned(&dir, &LISTEN_LIST);
	let mut err = Vec::new();

	derive(&dir, false, &mut err).unwrap();

	assert_eq!(recording_of(&dir, 1), 2);
	assert_eq!(recording_of(&dir, 2), 1);
	assert_eq!(
		said(&err),
		"index predates listener stat, derived from its listen, rebuild from a dump to fix\n"
	);
}

#[test]
fn an_index_already_holding_its_listener_stat_is_left_as_it_is() {
	let dir = scratch::of("user_stat", "stat");
	scanned(&dir, &LISTEN_LIST);
	fs::write(dir.join(USER_STAT), "derived").unwrap();
	let mut err = Vec::new();

	derive(&dir, false, &mut err).unwrap();

	assert_eq!(fs::read_to_string(dir.join(USER_STAT)).unwrap(), "derived");
	assert_eq!(said(&err), "");
}

#[test]
fn a_directory_that_is_no_index_is_left_without_a_stat() {
	let dir = scratch::of("user_stat", "bare");

	derive(&dir, false, &mut Vec::new()).unwrap();

	assert!(!dir.join(USER_STAT).exists());
}

#[test]
fn a_notice_the_writer_refuses_stops_the_derivation_before_it_writes() {
	let dir = scratch::of("user_stat", "refused");
	scanned(&dir, &LISTEN_LIST);

	let error = derive(&dir, false, &mut Refusing::to_say("predates listener stat")).unwrap_err();

	assert_eq!(error.to_string(), "refused to say predates listener stat");
	assert!(!dir.join(USER_STAT).exists());
}

#[test]
fn an_index_whose_session_cannot_spill_is_left_without_a_stat() {
	let dir = scratch::of("user_stat", "unspillable");
	scanned(&dir, &LISTEN_LIST);
	fs::write(dir.join("spill"), "a file").unwrap();

	let error = derive(&dir, false, &mut Vec::new()).unwrap_err();

	assert_eq!(
		error.to_string(),
		format!("cannot create {}", dir.join("spill").display())
	);
}

#[test]
fn listens_that_cannot_be_read_leave_the_index_without_its_listener_stat() {
	let dir = scratch::of("user_stat", "corrupt");
	scanned(&dir, &LISTEN_LIST);
	fs::write(dir.join(USER_LISTEN).join(shard(3)), "not parquet").unwrap();

	drop(derive(&dir, false, &mut Vec::new()).unwrap_err());

	assert!(!dir.join(USER_STAT).exists());
}
