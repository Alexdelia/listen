use crate::build::scan::size::{CHUNK, GIB, LANE_MEMORY, MIB, Size, batch, lane, parse};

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
	assert_eq!(lane(GIB / 2, 8), 1);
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
	assert_eq!(size.limit(), "9216MiB".to_string());
}
