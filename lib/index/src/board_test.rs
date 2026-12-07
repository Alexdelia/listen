use std::{cell::Cell, time::SystemTime};

use listen_clock::test_support::Manual;

use crate::{
	board::{Board, Planned},
	progress::Measure,
};

thread_local! {
	static BROKEN: Cell<bool> = const { Cell::new(false) };
}

const PLAN: [Stage; 2] = [Stage::First, Stage::Then];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
	First,
	Nowhere,
	Then,
}

impl Planned for Stage {
	type Cost = ();

	fn measure(self, &(): &()) -> Measure {
		match self {
			Self::First | Self::Nowhere => Measure::Step(4),
			Self::Then => Measure::Byte(1024),
		}
	}

	fn title(self) -> &'static str {
		if BROKEN.get() {
			return "}";
		}

		match self {
			Self::First => "first",
			Self::Nowhere => "nowhere",
			Self::Then => "then",
		}
	}
}

fn clock() -> Manual {
	Manual::at(SystemTime::UNIX_EPOCH)
}

fn board(clock: &Manual) -> Board<'_, Stage> {
	Board::of(clock, &PLAN, &()).unwrap()
}

fn worked(board: &Board<'_, Stage>, stage: Stage) -> miette::Result<bool> {
	board.run(stage, |bar| Ok(bar.is_finished()))
}

#[test]
fn every_planned_stage_can_be_started() {
	let clock = clock();
	let board = board(&clock);

	for stage in PLAN {
		let running = board.start(stage).unwrap();

		assert!(!running.is_finished(), "{}", stage.title());
	}
}

#[test]
fn a_stage_that_was_never_planned_has_no_bar_to_light_up() {
	let clock = clock();

	let refused = board(&clock).start(Stage::Nowhere).err().unwrap();

	assert_eq!(refused.to_string(), "no bar was planned for nowhere");
}

#[test]
fn a_stage_that_ran_is_finished_once_its_work_returns() {
	let clock = clock();
	let board = board(&clock);

	let done = worked(&board, Stage::First);

	assert!(!done.unwrap());
	assert!(board.start(Stage::First).unwrap().is_finished());
}

#[test]
fn a_stage_that_was_never_planned_never_runs_its_work() {
	let clock = clock();
	let board = board(&clock);

	let done = worked(&board, Stage::Nowhere);

	assert_eq!(
		done.unwrap_err().to_string(),
		"no bar was planned for nowhere"
	);
}

#[test]
fn a_stage_whose_title_the_bar_cannot_show_cannot_be_planned() {
	let clock = clock();
	BROKEN.set(true);

	let planned = Board::of(&clock, &PLAN, &());
	BROKEN.set(false);

	assert_eq!(
		planned.err().unwrap().to_string(),
		"failed to create progress style"
	);
}

#[test]
fn a_stage_whose_title_breaks_after_it_was_planned_cannot_start() {
	let clock = clock();
	let board = board(&clock);
	BROKEN.set(true);

	let started = board.start(Stage::First);
	BROKEN.set(false);

	assert_eq!(
		started.err().unwrap().to_string(),
		"failed to create progress style"
	);
}
