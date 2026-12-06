use std::{collections::HashMap, fs, path::Path};

use jiff::{Timestamp, fmt::strtime};

use crate::{
	own::{
		scan::{Scanned, of},
		test_support::{AAAA, BBBB, OTHER, OWN, dump, listen},
	},
	test_support::scratch,
};

fn scan(dir: &Path, own: u32) -> Scanned {
	let db = duckdb::Connection::open_in_memory().unwrap();

	of(&db, dir, own).unwrap()
}

#[test]
fn every_own_listen_of_a_recording_is_one_count_under_its_name() {
	let dir = dump(
		"counted",
		&[
			listen(OWN, AAAA, "2026-07-01 10:00:00"),
			listen(OWN, AAAA, "2026-07-02 10:00:00"),
			listen(OWN, BBBB, "2026-07-03 10:00:00"),
		],
	);

	let scanned = scan(&dir, OWN);
	let played = scanned
		.play
		.iter()
		.map(|play| (play.mbid.to_string(), play.plays))
		.collect::<HashMap<String, u32>>();

	assert_eq!(played.get(AAAA), Some(&2));
	assert_eq!(played.get(BBBB), Some(&1));
	assert_eq!(
		scanned.play.first().map(|play| play.track.clone()),
		Some("Fairy Dance".to_owned())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn what_another_listener_played_is_none_of_it() {
	let dir = dump(
		"other",
		&[
			listen(OWN, AAAA, "2026-07-01 10:00:00"),
			listen(OTHER, AAAA, "2026-07-01 10:00:00"),
			listen(OTHER, BBBB, "2026-07-01 10:00:00"),
		],
	);

	let scanned = scan(&dir, OWN);

	assert_eq!(scanned.play.len(), 1);
	assert_eq!(scanned.play.first().map(|play| play.plays), Some(1));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dump_holding_nothing_of_ours_leaves_us_with_nothing() {
	let dir = dump("absent", &[listen(OTHER, AAAA, "2026-07-01 10:00:00")]);

	assert!(scan(&dir, OWN).play.is_empty());
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn how_far_the_dump_covers_is_the_last_listen_it_holds_of_ours() {
	let dir = dump(
		"covered",
		&[
			listen(OWN, AAAA, "2026-07-01 10:00:00"),
			listen(OWN, BBBB, "2026-07-11 20:39:04"),
			listen(OTHER, AAAA, "2026-07-12 00:00:00"),
		],
	);

	let last = Timestamp::from_second(scan(&dir, OWN).covered)
		.and_then(|last| strtime::format("%Y-%m-%d %H:%M:%S", last))
		.ok();

	assert_eq!(last, Some("2026-07-11 20:39:04".to_owned()));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_listen_mapped_to_nothing_readable_is_skipped() {
	let dir = dump(
		"unreadable",
		&[
			listen(OWN, "not-an-mbid", "2026-07-01 10:00:00"),
			listen(OWN, AAAA, "2026-07-01 10:00:00"),
		],
	);

	let scanned = scan(&dir, OWN);

	assert_eq!(scanned.play.len(), 1);
	assert_eq!(
		scanned.play.first().map(|play| play.mbid.to_string()),
		Some(AAAA.to_owned())
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_listen_mapped_to_nothing_readable_is_still_a_listen_the_dump_holds() {
	let dir = dump(
		"unreadable_last",
		&[
			listen(OWN, AAAA, "2026-07-01 10:00:00"),
			listen(OWN, "not-an-mbid", "2026-07-11 20:39:04"),
		],
	);

	let last = Timestamp::from_second(scan(&dir, OWN).covered)
		.and_then(|last| strtime::format("%Y-%m-%d %H:%M:%S", last))
		.ok();

	assert_eq!(last, Some("2026-07-11 20:39:04".to_owned()));
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dump_holding_no_shard_has_nothing_to_count() {
	let dir = scratch::of("own", "shardless");

	let scanned = scan(&dir, OWN);

	assert!(scanned.play.is_empty());
	assert_eq!(scanned.covered, 0);
}

#[test]
fn a_dump_that_cannot_be_listed_is_not_counted() {
	let dir = scratch::of("own", "scan_unlisted").join("missing");
	let db = duckdb::Connection::open_in_memory().unwrap();

	let error = of(&db, &dir, OWN).err().unwrap();

	assert_eq!(error.to_string(), format!("cannot list {}", dir.display()));
}

#[test]
fn a_shard_that_is_no_parquet_is_not_counted() {
	let dir = scratch::of("own", "corrupt");
	fs::write(dir.join("0.parquet"), "not parquet").unwrap();
	let db = duckdb::Connection::open_in_memory().unwrap();

	drop(of(&db, &dir, OWN).err().unwrap());
}
