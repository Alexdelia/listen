use crate::{
	build::scan::size::{CHUNK, GIB, LANE_MEMORY, MIB, Size, batch, lane, offered, parse},
	test_support::{refusing::Refusing, said::said},
};

#[test]
fn duckdb_says_what_it_would_take_and_it_reads_back_in_bytes() {
	assert_eq!(parse("12.4 GiB"), Some(13_314_398_617));
	assert_eq!(parse("9.3 GiB"), Some(9_985_798_963));
	assert_eq!(parse("512.0 MiB"), Some(512 * MIB));
	assert_eq!(parse("1024 KiB"), Some(MIB));
}

#[test]
fn a_limit_without_a_unit_is_not_a_size() {
	assert_eq!(parse("-1"), None);
	assert_eq!(parse(""), None);
	assert_eq!(parse("12.4 parsecs"), None);
}

#[test]
fn a_machine_that_will_not_say_runs_one_query_at_a_time() {
	assert_eq!(lane(LANE_MEMORY, 8), 1);
}

#[test]
fn a_lane_is_worth_its_memory_and_never_outnumbers_the_threads() {
	assert_eq!(lane(9 * GIB, 8), 4);
	assert_eq!(lane(64 * GIB, 8), 8);
	assert_eq!(lane(512 * MIB, 8), 1);
}

#[test]
fn the_dump_is_split_into_slices_of_a_size_a_query_can_digest() {
	assert_eq!(batch(191 * GIB, 1526), 48);
	assert_eq!(batch(CHUNK, 1526), 1);
}

#[test]
fn a_slice_never_holds_less_than_a_shard() {
	assert_eq!(batch(191 * GIB, 4), 4);
	assert_eq!(batch(0, 0), 1);
}

#[test]
fn the_memory_the_build_takes_leaves_the_machine_some() {
	let size = Size::of(12 * GIB, 191 * GIB, 1526);

	assert_eq!(size.memory, 9 * GIB);
	assert_eq!(size.limit(), "9216MiB");
}

#[test]
fn a_size_a_unit_leaves_unnamed_is_not_a_size() {
	assert_eq!(parse("..5 GiB"), None);
	assert_eq!(parse("1..5 GiB"), None);
}

#[test]
fn every_unit_duckdb_may_name_reads_back_in_bytes() {
	assert_eq!(parse("7 B"), Some(7));
	assert_eq!(parse("7 bytes"), Some(7));
	assert_eq!(parse("2 GiB"), Some(2 * GIB));
	assert_eq!(parse("2 TiB"), Some(2 * 1024 * GIB));
}

#[test]
fn the_memory_duckdb_would_take_is_read_off_the_connection() {
	let db = duckdb::Connection::open_in_memory().unwrap();
	db.execute_batch("set memory_limit='1GiB'").unwrap();

	let offered = offered(&db);

	assert!(offered > 900 * MIB && offered <= GIB, "{offered}");
}

#[test]
fn a_size_is_told_in_the_units_a_person_reads() {
	let size = Size {
		batch: 48,
		lane: 4,
		memory: 9 * GIB,
		thread: 8,
	};
	let mut out = Vec::new();

	size.tell(&mut out).unwrap();

	assert_eq!(
		said(&out),
		"8 thread, 9.00 GiB memory, 4 query at once, dump read in 48 slice\n"
	);
}

#[test]
fn a_writer_refusing_the_size_fails_the_telling() {
	let size = Size::of(12 * GIB, 191 * GIB, 1526);

	let failure = size.tell(&mut Refusing::to_say("memory")).unwrap_err();

	assert_eq!(failure.to_string(), "refused to say memory");
}
