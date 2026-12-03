use std::time::SystemTime;

use listen_clock::test_support::Manual;

use crate::{
	absorb::stage::{PLAN, Stage},
	board::{Board, Chain, ONCE, Planned as _},
	index::layout::BUCKET,
	progress::{Measure, WIDTH},
};

fn chain() -> Chain {
	Chain {
		dump: 30,
		byte: 6 << 30,
	}
}

#[test]
fn the_whole_absorb_is_on_one_board_before_the_first_byte_is_fetched() {
	let clock = Manual::at(SystemTime::UNIX_EPOCH);
	let board = Board::of(&clock, &PLAN, &chain()).unwrap();

	for stage in PLAN {
		let running = board.start(stage).unwrap();

		assert!(!running.is_finished(), "{}", stage.title());
	}
}

#[test]
fn a_fetch_stage_is_measured_over_the_whole_chain_not_one_dump() {
	let chain = chain();

	assert!(matches!(
		Stage::Download.measure(&chain),
		Measure::Byte(byte) if byte == chain.byte
	));
	assert!(matches!(
		Stage::Fold.measure(&chain),
		Measure::Step(step) if step == chain.dump
	));
}

#[test]
fn a_merge_stage_is_measured_in_buckets_or_in_one_step() {
	let chain = chain();

	assert!(matches!(
		Stage::Listen.measure(&chain),
		Measure::Step(step) if step == u64::from(BUCKET)
	));
	assert!(matches!(
		Stage::Recording.measure(&chain),
		Measure::Step(ONCE)
	));
}

#[test]
fn a_title_never_outgrows_the_column_it_is_printed_in() {
	for stage in PLAN {
		assert!(stage.title().len() <= WIDTH, "{}", stage.title());
	}
}
