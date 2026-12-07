use listen_clock::Clock;

use super::super::{
	super::board::{Board, Chain},
	stage::{self, Stage},
};

pub(in crate::absorb) fn board(clock: &dyn Clock) -> Board<'_, Stage> {
	Board::of(clock, &stage::PLAN, &Chain { dump: 1, byte: 0 }).unwrap()
}
