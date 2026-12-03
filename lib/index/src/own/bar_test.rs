use crate::{
	board::{Board, Chain},
	own::{
		bar::Started,
		stage::{PLAN, Stage},
	},
	test_support::clock::fixed,
};

const BYTE: u64 = 6 << 30;
const DUMP: u64 = 30;

fn chain() -> Chain {
	Chain {
		byte: BYTE,
		dump: DUMP,
	}
}

#[test]
fn the_four_stages_of_the_fold_are_started_together() {
	let clock = fixed();
	let board = Board::of(&clock, &PLAN, &chain()).unwrap();

	let started = Started::of(&board).unwrap();
	let bar = started.bar();

	assert_eq!(bar.downloading.length(), Some(BYTE));
	assert_eq!(bar.unpacking.length(), Some(BYTE));
	assert_eq!(bar.verifying.length(), Some(DUMP));
	assert_eq!(bar.folding.length(), Some(DUMP));
}

#[test]
fn a_stage_missing_from_the_plan_stops_the_fold_before_any_work() {
	let clock = fixed();

	for missing in PLAN {
		let plan: Vec<Stage> = PLAN.into_iter().filter(|stage| *stage != missing).collect();
		let board = Board::of(&clock, &plan, &chain()).unwrap();

		let error = Started::of(&board).err().unwrap();

		assert!(
			error.to_string().starts_with("no bar was planned for "),
			"{error}"
		);
	}
}
