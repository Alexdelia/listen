use listen_clock::Wall;

use crate::{
	board::{Board, ONCE, Planned},
	build::stage::{PLAN, Stage},
	index::layout::BUCKET,
	progress::WIDTH,
};

#[test]
fn every_stage_of_a_build_is_on_the_board_before_the_first_one_runs() {
	let board = Board::of(&Wall, &PLAN, &48usize).unwrap_or_else(|_| unreachable!());

	for stage in PLAN {
		assert!(board.start(stage).is_ok(), "{}", stage.title());
	}
}

#[test]
fn what_a_stage_is_worth_is_read_off_how_the_dump_was_sliced() {
	assert_eq!(Stage::Library.total(48), 48);
	assert_eq!(Stage::Artist.total(48), 48);
	assert_eq!(Stage::Listen.total(48), u64::from(BUCKET));
	assert_eq!(Stage::Pool.total(48), ONCE);
}

#[test]
fn a_title_never_outgrows_the_column_it_is_printed_in() {
	for stage in PLAN {
		assert!(stage.title().len() <= WIDTH, "{}", stage.title());
	}
}
