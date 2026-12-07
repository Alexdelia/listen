use crate::{
	board::{Board, Chain, Planned as _},
	own::stage::{PLAN, Stage},
	progress::{Measure, WIDTH},
	test_support::clock::fixed,
};

fn chain() -> Chain {
	Chain {
		dump: 30,
		byte: 6 << 30,
	}
}

#[test]
fn the_whole_fold_is_on_one_board_before_the_first_byte_is_fetched() {
	let clock = fixed();
	let board = Board::of(&clock, &PLAN, &chain()).unwrap();

	for stage in PLAN {
		drop(
			board
				.start(stage)
				.unwrap_or_else(|error| panic!("{}: {error}", stage.title())),
		);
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
		Stage::Unpack.measure(&chain),
		Measure::Byte(byte) if byte == chain.byte
	));
	assert!(matches!(
		Stage::Verify.measure(&chain),
		Measure::Step(step) if step == chain.dump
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
