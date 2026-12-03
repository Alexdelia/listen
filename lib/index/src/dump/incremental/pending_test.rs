use listen_process::test_support::Script;

use crate::test_support::reply::{failed, printed};

use super::{
	super::rsync,
	pending::{chained, pending, pending_of},
	test_support::{MEBI, THREE_MEBI, TWO_MEBI, entry, stamped_entry},
	url::{ARCHIVE, EXT, SUFFIX},
};

const COVERED: &str = "2026-09-21 23:59:59.155180+00:00";
const LISTING: &str = "\
receiving file list ... done
drwxr-xr-x 4,096 2026/09/22 00:00:03 listenbrainz-dump-2672-20260922-000003-incremental
-rw-r--r-- 1,048,576 2026/09/22 00:00:03 listenbrainz-dump-2672-20260922-000003-incremental/listenbrainz-spark-dump-2672-20260922-000003-incremental.tar
-rw-r--r-- 2,097,152 2026/09/23 00:00:03 listenbrainz-dump-2674-20260923-000003-incremental/listenbrainz-spark-dump-2674-20260923-000003-incremental.tar
-rw-r--r-- 3,145,728 2026/09/22 00:00:02 listenbrainz-dump-2673-20260922-000002-incremental/listenbrainz-spark-dump-2673-20260922-000002-incremental.tar
";

fn listed(name: &str) -> Vec<rsync::Entry> {
	vec![entry(
		&format!("{name}/{ARCHIVE}2636-20260822-000002{SUFFIX}{EXT}"),
		1 << 20,
	)]
}

fn numbered(stem_list: &[&str]) -> Vec<rsync::Entry> {
	stem_list
		.iter()
		.map(|stem| stamped_entry(stem, MEBI))
		.collect()
}

#[test]
fn a_listed_archive_yields_the_dump_it_belongs_to() {
	let found = pending_of(&listed("listenbrainz-dump-2636-20260822-000002-incremental")[0]);

	assert_eq!(
		found.as_ref().map(|one| one.name.as_str()),
		Some("listenbrainz-dump-2636-20260822-000002-incremental")
	);
	assert_eq!(
		found.as_ref().map(|one| one.archive.as_str()),
		Some("listenbrainz-spark-dump-2636-20260822-000002-incremental.tar")
	);
	assert_eq!(found.map(|one| one.reach), Some(20_260_822_000_002));
}

#[test]
fn the_chain_is_walked_in_the_order_it_was_numbered_not_the_second_it_was_named_after() {
	let listed = numbered(&[
		"2673-20260922-000002",
		"2672-20260922-000003",
		"2674-20260923-000003",
	]);

	let chain: Vec<u32> = chained(&listed, 20_260_921_000_003, None)
		.iter()
		.map(|waiting| waiting.number)
		.collect();

	assert_eq!(chain, [2672, 2673, 2674]);
}

#[test]
fn once_the_number_read_through_is_known_every_dump_numbered_past_it_is_pending_whatever_its_name_says()
 {
	let listed = numbered(&[
		"2672-20260922-000003",
		"2673-20260922-000002",
		"2674-20260923-000003",
		"2675-20260923-000003",
	]);

	let after_2672: Vec<u32> = chained(&listed, 20_260_922_000_003, Some(2672))
		.iter()
		.map(|waiting| waiting.number)
		.collect();
	let after_2674: Vec<u32> = chained(&listed, 20_260_923_000_003, Some(2674))
		.iter()
		.map(|waiting| waiting.number)
		.collect();

	assert_eq!(after_2672, [2673, 2674, 2675]);
	assert_eq!(after_2674, [2675]);
}

#[test]
fn an_archive_outside_a_dump_directory_is_not_pending() {
	assert!(pending_of(&entry("LATEST", 1)).is_none());
}

#[test]
fn a_directory_not_named_after_a_dump_holds_nothing_pending() {
	assert!(pending_of(&entry("somewhere/archive.tar", 1)).is_none());
}

#[test]
fn the_published_chain_is_listed_through_rsync_past_what_the_index_covers() {
	let script = Script::new(vec![printed(LISTING)]);

	let chain = pending(&script, COVERED, None).unwrap();

	assert_eq!(
		chain
			.iter()
			.map(|waiting| (waiting.number, waiting.size))
			.collect::<Vec<_>>(),
		[(2672, MEBI), (2673, THREE_MEBI), (2674, TWO_MEBI)]
	);
	let call = script.calls().remove(0);
	assert_eq!(call.program(), "rsync");
	assert_eq!(
		call.argument_slice(),
		[
			"--list-only",
			"--recursive",
			"--include=*/",
			"--include=listenbrainz-spark-dump-*-incremental.tar",
			"--exclude=*",
			"rsync://data.metabrainz.org/musicbrainz/listenbrainz/incremental/"
		]
	);
}

#[test]
fn a_chain_read_through_a_number_lists_what_is_numbered_past_it() {
	let script = Script::new(vec![printed(LISTING)]);

	let chain = pending(&script, COVERED, Some(2673)).unwrap();

	assert_eq!(
		chain
			.iter()
			.map(|waiting| waiting.number)
			.collect::<Vec<_>>(),
		[2674]
	);
}

#[test]
fn a_timestamp_nothing_can_be_held_against_lists_nothing() {
	let script = Script::new(vec![printed(LISTING)]);

	let error = pending(&script, "not a timestamp", None).err().unwrap();

	assert_eq!(
		error.to_string(),
		"cannot read the timestamp not a timestamp"
	);
	assert_eq!(script.calls(), Vec::new());
}

#[test]
fn a_listing_rsync_refuses_is_an_error() {
	let script = Script::new(vec![failed(23, "no such module\n")]);

	let error = pending(&script, "2026-09-22 00:00:03.155180+00:00", None)
		.err()
		.unwrap();

	assert!(
		error.to_string().starts_with("rsync could not list "),
		"{error}"
	);
}
