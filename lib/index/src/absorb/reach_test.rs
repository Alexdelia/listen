use std::fs;

use crate::{
	absorb::{
		reach::taken,
		test_support::{
			BEFORE_THE_INDEX, BUILT, NEXT, POOLED, absorb, built, day, incremental, listenless,
			plays,
		},
		work,
	},
	index,
};

#[test]
fn a_dump_reaching_back_into_the_index_is_never_counted_twice() {
	let (dir, index, meta) = built("overlap");
	let held = plays(&index, POOLED, 0);

	let reach = absorb(&index, &meta, &incremental(&dir, BEFORE_THE_INDEX, &day()))
		.unwrap_or_else(|_| unreachable!());

	assert_eq!(plays(&index, POOLED, 0), held);
	assert_eq!(reach.absorbed, 0);
	assert_eq!(reach.gap.len(), 1);
	assert_eq!(reach.covered, NEXT);
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_dump_holding_no_listen_folds_nothing_and_carries_the_index_to_its_end() {
	let (dir, index, meta) = built("listenless");
	let held = plays(&index, POOLED, 0);

	let reach = absorb(&index, &meta, &listenless(&dir)).unwrap_or_else(|e| unreachable!("{e}"));

	assert_eq!(plays(&index, POOLED, 0), held);
	assert_eq!(reach.covered, NEXT);
	assert!(reach.gap.is_empty());
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_dump_skipped_as_already_held_is_still_one_the_index_read_through() {
	let (dir, index, meta) = built("skipped_through");

	let reach = absorb(&index, &meta, &incremental(&dir, BEFORE_THE_INDEX, &day()))
		.unwrap_or_else(|e| unreachable!("{e}"));

	assert_eq!(reach.absorbed, 0);
	assert_eq!(reach.through, Some(2594));
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_index_records_the_number_of_the_last_dump_it_absorbed() {
	let (dir, index, meta) = built("through");

	let _ = absorb(&index, &meta, &incremental(&dir, BUILT, &day()));

	assert_eq!(
		index::meta::read(&index)
			.unwrap_or_else(|_| unreachable!())
			.through,
		Some(2594)
	);
	let _ = fs::remove_dir_all(&dir);
}

#[test]
fn absorbing_the_same_dump_again_never_counts_it_twice() {
	let (dir, index, meta) = built("idempotent");

	let _ = absorb(&index, &meta, &incremental(&dir, BUILT, &day()));
	let meta = index::meta::read(&index).unwrap_or_else(|_| unreachable!());
	let once = plays(&index, POOLED, 0);

	let work = work::open(&index, meta.covered()).unwrap_or_default();
	let db = index::session::of(&work).unwrap_or_else(|_| unreachable!());
	let mut reach = work::reach(&work, &meta);
	let again = incremental(&dir, BUILT, &day());

	assert!(taken(&db, &work, &mut reach, &again).is_ok());

	assert_eq!(
		reach.absorbed, 0,
		"a dump the index already reached is skipped"
	);
	assert_eq!(
		reach.covered,
		meta.covered(),
		"what the index reaches never moves backwards"
	);
	assert!(
		reach.gap.is_empty(),
		"a dump holding no window of its own leaves no hole to repair"
	);
	assert_eq!(plays(&index, POOLED, 0), once);
	let _ = fs::remove_dir_all(&dir);
}
