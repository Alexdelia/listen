use listen_clock::Wall;

use crate::{
	board::{Board, Chain, Planned},
	own::stage::{PLAN, Stage},
	progress::{Measure, WIDTH},
};

fn chain() -> Chain {
	Chain {
		dump: 30,
		byte: 6 << 30,
	}
}

#[test]
fn the_whole_fold_is_on_one_board_before_the_first_byte_is_fetched() {
	let board = Board::of(&Wall, &PLAN, &chain()).unwrap_or_else(|_| unreachable!());

	for stage in PLAN {
		assert!(board.start(stage).is_ok(), "{}", stage.title());
	}
}

#[test]
fn a_fetch_stage_is_measured_over_every_pending_dump_not_one() {
	let chain = chain();

	assert!(matches!(
		Stage::Download.measure(&chain),
		Measure::Byte(byte) if byte == chain.byte
	));
	assert!(matches!(
		Stage::Listen.measure(&chain),
		Measure::Step(step) if step == chain.dump
	));
}

#[test]
fn a_title_never_outgrows_the_column_it_is_printed_in() {
	for stage in PLAN {
		assert!(stage.title().len() <= WIDTH, "{}", stage.title());
	}
}
