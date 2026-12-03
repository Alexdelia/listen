use std::fs;

use listen_clock::Wall;

use crate::{
	absorb::{
		merge::merge,
		reach::taken,
		recording, stage,
		test_support::{
			BUILT, DECLARED, FRESH, LATER, OTHER_RECORDING, POOLED, built, day, following,
			incremental, morrow, one, plays,
		},
		work,
	},
	board::{Board, Chain},
	index,
};

#[test]
fn a_merge_left_half_done_is_redone_over_a_dump_folded_after_it() {
	let (dir, index, meta) = built("resumed");
	let work = work::open(&index, meta.covered()).unwrap_or_default();
	let db = index::session::of(&work).unwrap_or_else(|_| unreachable!());
	let mut reach = work::reach(&work, &meta);
	let board = Board::of(&Wall, &stage::PLAN, &Chain { dump: 2, byte: 0 })
		.unwrap_or_else(|_| unreachable!());

	taken(&db, &work, &mut reach, &incremental(&dir, BUILT, &day()))
		.unwrap_or_else(|e| unreachable!("{e}"));
	let staged =
		work::merging(&index, &work, &reach.covered).unwrap_or_else(|e| unreachable!("{e}"));
	recording::of(&db, &board, &staged).unwrap_or_else(|e| unreachable!("{e}"));

	taken(&db, &work, &mut reach, &following(&dir, &morrow()))
		.unwrap_or_else(|e| unreachable!("{e}"));
	merge(&db, &board, &index, &work, &meta, reach).unwrap_or_else(|e| unreachable!("{e}"));

	assert_eq!(
		one::<i64>(&index, "select count(*)::bigint from recording"),
		i64::try_from(DECLARED + OTHER_RECORDING + 2).unwrap_or_default(),
		"the dump folded after the merge died reaches the index too"
	);
	assert_eq!(plays(&index, POOLED, FRESH + 1), 3);
	assert_eq!(plays(&index, POOLED, FRESH), 3);
	assert_eq!(
		index::meta::read(&index)
			.unwrap_or_else(|_| unreachable!())
			.covered(),
		LATER
	);
	let _ = fs::remove_dir_all(&dir);
}
