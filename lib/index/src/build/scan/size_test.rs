use crate::{
	build::scan::size::{CHUNK, LANE_MEMORY, Size, batch, lane},
	memory::{GIB, MIB},
	test_support::{refusing::Refusing, said::said},
};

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
