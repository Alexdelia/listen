use std::io::Write;

use super::{
	super::{board::Board, index::layout::RECORDING_LISTENER, part, recording_listener},
	stage::Stage,
	work::Merge,
};

pub(super) fn of(
	db: &duckdb::Connection,
	board: &Board<'_, Stage>,
	merge: &Merge,
	keep: bool,
	err: &mut dyn Write,
) -> miette::Result<()> {
	part::step(
		db,
		board,
		Stage::Listener,
		&merge.into.join(RECORDING_LISTENER),
		&recording_listener::counted(&merge.into),
		keep,
		err,
	)
}
