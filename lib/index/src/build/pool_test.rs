use std::fs;

use crate::{
	build::{
		own::Listener,
		pool::{self, Pool},
		test_support::{DECLARED, OWN, POOL_USER, nobody_declared, scanned, whole},
	},
	test_support::{clock::fixed, refusing::Refusing, said::said, scratch},
};

const UNKNOWN: Listener = Listener {
	known: None,
	named: None,
};

fn listeners(pool: &Pool) -> Vec<u32> {
	let db = duckdb::Connection::open_in_memory().unwrap();
	let mut statement = db
		.prepare(&format!(
			"select user_id::uinteger from {pool} order by 1",
			pool = pool.read()
		))
		.unwrap();

	statement
		.query_map([], |row| row.get(0))
		.unwrap()
		.map(Result::unwrap)
		.collect()
}

#[test]
fn the_pool_is_every_listener_repeating_enough_recordings_but_the_own_one() {
	let dir = scratch::of("pool", "membership");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &whole(&dir));

	let pool = pool::of(&scan, &library, DECLARED, UNKNOWN, &mut Vec::new()).unwrap();

	assert_eq!(pool.own, OWN);
	assert_eq!(
		listeners(&pool),
		(OWN + 1..=OWN + POOL_USER).collect::<Vec<_>>()
	);
}

#[test]
fn a_pool_reads_back_as_the_parquet_it_was_written_to() {
	let dir = scratch::of("pool", "read");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &whole(&dir));

	let pool = pool::of(&scan, &library, DECLARED, UNKNOWN, &mut Vec::new()).unwrap();

	assert_eq!(
		pool.read(),
		format!("read_parquet('{}')", pool.path.display())
	);
	assert!(pool.path.is_file());
}

#[test]
fn a_named_listener_is_left_out_of_the_pool_whoever_the_declaration_points_at() {
	let dir = scratch::of("pool", "named");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &whole(&dir));
	let named = Listener {
		known: None,
		named: Some(OWN + 1),
	};

	let pool = pool::of(&scan, &library, DECLARED, named, &mut Vec::new()).unwrap();

	assert_eq!(pool.own, OWN + 1);
	assert!(!listeners(&pool).contains(&(OWN + 1)));
	assert!(listeners(&pool).contains(&OWN));
}

#[test]
fn a_declaration_no_listener_played_cannot_single_out_a_pool() {
	let dir = scratch::of("pool", "nobody");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &nobody_declared(&dir));

	let failure = pool::of(&scan, &library, DECLARED, UNKNOWN, &mut Vec::new()).unwrap_err();

	assert!(
		failure.to_string().contains("no listener in the dump"),
		"{failure}"
	);
}

#[test]
fn what_the_own_listener_was_said_to_be_is_said_before_the_pool_is_cut() {
	let dir = scratch::of("pool", "said");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &whole(&dir));
	let mut out = Vec::new();

	let pool = pool::of(&scan, &library, DECLARED, UNKNOWN, &mut out).unwrap();

	assert_eq!(pool.own, OWN);
	assert_eq!(
		said(&out),
		"own listenbrainz user 1: 100% of declared library, runner up 6\n"
	);
}

#[test]
fn a_pool_that_cannot_be_written_fails_after_the_own_listener_was_said() {
	let dir = scratch::of("pool", "unwritable");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &whole(&dir));
	let writing = scan.work().join("user.writing");
	fs::create_dir_all(writing.join("in-the-way")).unwrap();
	let mut out = Vec::new();

	let failure = pool::of(&scan, &library, DECLARED, UNKNOWN, &mut out).unwrap_err();

	assert!(
		format!("{failure:?}").contains("Is a directory"),
		"{failure:?}"
	);
	assert!(said(&out).starts_with("own listenbrainz user 1"));
}

#[test]
fn a_writer_refusing_to_name_the_own_listener_stops_the_pool() {
	let dir = scratch::of("pool", "refused");
	let clock = fixed();
	let (scan, library) = scanned(&clock, &dir, &whole(&dir));

	let failure = pool::of(
		&scan,
		&library,
		DECLARED,
		UNKNOWN,
		&mut Refusing::to_say("own listenbrainz user"),
	)
	.unwrap_err();

	assert_eq!(failure.to_string(), "refused to say own listenbrainz user");
}
