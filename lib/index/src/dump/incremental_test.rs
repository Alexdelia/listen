use std::fs;

use crate::dump::{
	incremental::{
		ARCHIVE, END, EXT, Pending, SEQUENCE, START, SUFFIX, chained, pending_of, read, stem,
		weight,
	},
	listen, rsync,
};

fn entry(name: &str, size: u64) -> rsync::Entry {
	rsync::Entry {
		name: name.to_string(),
		size,
	}
}

fn listed(name: &str) -> Vec<rsync::Entry> {
	vec![entry(
		&format!(
			"{name}/{ARCHIVE}{stem}{SUFFIX}{EXT}",
			stem = "2636-20260822-000002"
		),
		1 << 20,
	)]
}

#[test]
fn a_listed_archive_yields_the_dump_it_belongs_to() {
	let pending = pending_of(&listed("listenbrainz-dump-2636-20260822-000002-incremental")[0]);

	assert_eq!(
		pending.as_ref().map(|pending| pending.name.as_str()),
		Some("listenbrainz-dump-2636-20260822-000002-incremental")
	);
	assert_eq!(
		pending.as_ref().map(|pending| pending.archive.as_str()),
		Some("listenbrainz-spark-dump-2636-20260822-000002-incremental.tar")
	);
	assert_eq!(
		pending.map(|pending| pending.reach),
		Some(20_260_822_000_002)
	);
}

#[test]
fn the_chain_is_walked_in_the_order_it_was_numbered_not_the_second_it_was_named_after() {
	let listed: Vec<rsync::Entry> = [
		"2673-20260922-000002",
		"2672-20260922-000003",
		"2674-20260923-000003",
	]
	.iter()
	.map(|stem| {
		entry(
			&format!(
				"{prefix}{stem}{SUFFIX}/{ARCHIVE}{stem}{SUFFIX}{EXT}",
				prefix = listen::PREFIX
			),
			1 << 20,
		)
	})
	.collect();

	let chain: Vec<u32> = chained(&listed, 20_260_921_000_003, None)
		.iter()
		.map(|pending| pending.number)
		.collect();

	assert_eq!(chain, [2672, 2673, 2674]);
}

#[test]
fn once_the_number_read_through_is_known_every_dump_numbered_past_it_is_pending_whatever_its_name_says()
 {
	let listed: Vec<rsync::Entry> = [
		"2672-20260922-000003",
		"2673-20260922-000002",
		"2674-20260923-000003",
		"2675-20260923-000003",
	]
	.iter()
	.map(|stem| {
		entry(
			&format!(
				"{prefix}{stem}{SUFFIX}/{ARCHIVE}{stem}{SUFFIX}{EXT}",
				prefix = listen::PREFIX
			),
			1 << 20,
		)
	})
	.collect();

	let after_2672: Vec<u32> = chained(&listed, 20_260_922_000_003, Some(2672))
		.iter()
		.map(|pending| pending.number)
		.collect();
	let after_2674: Vec<u32> = chained(&listed, 20_260_923_000_003, Some(2674))
		.iter()
		.map(|pending| pending.number)
		.collect();

	assert_eq!(after_2672, [2673, 2674, 2675]);
	assert_eq!(after_2674, [2675]);
}

#[test]
fn an_archive_outside_a_dump_directory_is_not_pending() {
	assert!(pending_of(&entry("LATEST", 1)).is_none());
}

#[test]
fn what_the_chain_weighs_is_the_sum_of_its_archives() {
	let pending: Vec<Pending> = ["2634-20260820-000003", "2635-20260821-000003"]
		.iter()
		.enumerate()
		.filter_map(|(step, stem)| {
			pending_of(&entry(
				&format!(
					"{prefix}{stem}{SUFFIX}/{ARCHIVE}{stem}{SUFFIX}{EXT}",
					prefix = listen::PREFIX
				),
				1 << (20 + step),
			))
		})
		.collect();

	assert_eq!(pending.len(), 2);
	assert_eq!(
		weight(&pending.iter().collect::<Vec<_>>()),
		(1 << 20) + (1 << 21)
	);
}

#[test]
fn the_directory_inside_an_archive_is_named_after_it() {
	assert_eq!(
		stem("listenbrainz-spark-dump-2636-20260822-000002-incremental.tar"),
		"listenbrainz-spark-dump-2636-20260822-000002-incremental"
	);
}

#[test]
fn a_dump_written_to_another_schema_is_refused() {
	let dir = crate::test_support::scratch::of("incremental", "schema");
	let _ = fs::write(dir.join(SEQUENCE), b"2");

	let said = read(
		&dir,
		"listenbrainz-dump-2636-20260822-000002-incremental",
		2636,
	)
	.err()
	.map(|e| format!("{e:?}"))
	.unwrap_or_default();

	assert!(said.contains("schema"), "{said}");
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_dump_of_the_schema_this_reads_yields_the_window_it_covers() {
	let dir = crate::test_support::scratch::of("incremental", "window");
	let _ = fs::write(dir.join(SEQUENCE), b"1\n");
	let _ = fs::write(dir.join(START), b"2026-08-21 00:00:03.155180+00:00\n");
	let _ = fs::write(dir.join(END), b"2026-08-22 00:00:02.641933+00:00\n");

	let read = read(
		&dir,
		"listenbrainz-dump-2636-20260822-000002-incremental",
		2636,
	);

	assert_eq!(
		read.as_ref().map(|read| read.start.as_str()).ok(),
		Some("2026-08-21 00:00:03.155180+00:00")
	);
	assert_eq!(
		read.map(|read| read.end).ok(),
		Some("2026-08-22 00:00:02.641933+00:00".to_string())
	);
	let _ = fs::remove_dir_all(&dir);
}
