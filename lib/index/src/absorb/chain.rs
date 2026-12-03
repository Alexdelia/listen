use std::path::Path;

use listen_process::System;
use listen_terminal::Complaint;

use super::{
	super::{
		board::Board,
		dump::{self, Incremental, Pending},
		keep,
	},
	stage::Stage,
};

pub(super) fn each(
	board: &Board<'_, Stage>,
	root: &Path,
	pending: &[&Pending],
	mut fold: impl FnMut(&Incremental) -> miette::Result<()>,
) -> miette::Result<()> {
	let downloading = board.start(Stage::Download)?;
	let verifying = board.start(Stage::Verify)?;
	let unpacking = board.start(Stage::Unpack)?;
	let folding = board.start(Stage::Fold)?;

	dump::each(
		&System,
		&mut Complaint,
		keep::requested(),
		root,
		pending,
		&dump::Bar {
			downloading: &downloading,
			verifying: &verifying,
			unpacking: &unpacking,
			folding: &folding,
		},
		&mut fold,
	)
}
