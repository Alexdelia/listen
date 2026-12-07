use std::fs;

use crate::test_support::scratch;

use super::dump::{END, SEQUENCE, START, read};

#[test]
fn a_dump_written_to_another_schema_is_refused() {
	let dir = scratch::of("incremental", "schema");
	fs::write(dir.join(SEQUENCE), b"2").unwrap();

	let error = read(
		&dir,
		"listenbrainz-dump-2636-20260822-000002-incremental",
		2636,
	)
	.err()
	.unwrap();

	assert_eq!(
		error.to_string(),
		"listenbrainz-dump-2636-20260822-000002-incremental is written to schema 2, this reads schema 1"
	);
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dump_of_the_schema_this_reads_yields_the_window_it_covers() {
	let dir = scratch::of("incremental", "window");
	fs::write(dir.join(SEQUENCE), b"1\n").unwrap();
	fs::write(dir.join(START), b"2026-08-21 00:00:03.155180+00:00\n").unwrap();
	fs::write(dir.join(END), b"2026-08-22 00:00:02.641933+00:00\n").unwrap();

	let read = read(
		&dir,
		"listenbrainz-dump-2636-20260822-000002-incremental",
		2636,
	)
	.unwrap();

	assert_eq!(read.start, "2026-08-21 00:00:03.155180+00:00");
	assert_eq!(read.end, "2026-08-22 00:00:02.641933+00:00");
	fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dump_without_its_schema_marker_cannot_be_read() {
	let dir = scratch::of("incremental", "no_schema");

	let error = read(&dir, "listenbrainz-dump-2636", 2636).err().unwrap();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", dir.join(SEQUENCE).display())
	);
}

#[test]
fn a_dump_without_its_start_cannot_be_read() {
	let dir = scratch::of("incremental", "no_start");
	fs::write(dir.join(SEQUENCE), b"1\n").unwrap();

	let error = read(&dir, "listenbrainz-dump-2636", 2636).err().unwrap();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", dir.join(START).display())
	);
}

#[test]
fn a_dump_without_its_end_cannot_be_read() {
	let dir = scratch::of("incremental", "no_end");
	fs::write(dir.join(SEQUENCE), b"1\n").unwrap();
	fs::write(dir.join(START), b"2026-08-21 00:00:03.155180+00:00\n").unwrap();

	let error = read(&dir, "listenbrainz-dump-2636", 2636).err().unwrap();

	assert_eq!(
		error.to_string(),
		format!("cannot read {}", dir.join(END).display())
	);
}
