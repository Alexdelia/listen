use crate::{
	board::{Board, Planned},
	progress::Measure,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
	First,
	Then,
	Nowhere,
}

const PLAN: [Stage; 2] = [Stage::First, Stage::Then];

impl Planned for Stage {
	type Cost = ();

	fn title(self) -> &'static str {
		match self {
			Self::First => "first",
			Self::Then => "then",
			Self::Nowhere => "nowhere",
		}
	}

	fn measure(self, (): &()) -> Measure {
		match self {
			Self::First | Self::Nowhere => Measure::Step(4),
			Self::Then => Measure::Byte(1024),
		}
	}
}

fn board() -> Board<Stage> {
	Board::of(&PLAN, &()).unwrap_or_else(|_| unreachable!())
}

#[test]
fn every_planned_stage_can_be_started() {
	let board = board();

	for stage in PLAN {
		assert!(board.start(stage).is_ok(), "{}", stage.title());
	}
}

#[test]
fn a_stage_that_was_never_planned_has_no_bar_to_light_up() {
	assert!(board().start(Stage::Nowhere).is_err());
}

#[test]
fn a_stage_that_ran_is_finished_once_its_work_returns() {
	let board = board();

	let done = board.run(Stage::First, |bar| {
		assert!(!bar.is_finished());

		Ok(7)
	});

	assert_eq!(done.unwrap_or_default(), 7);
	assert!(board.start(Stage::First).is_ok());
}
