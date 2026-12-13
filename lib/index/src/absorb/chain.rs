use std::{io::Write, path::Path, sync::Mutex};

use super::{
	super::{
		Source,
		board::Board,
		dump::{self, Incremental, Pending, Shared},
	},
	stage::Stage,
};

pub(super) fn each(
	board: &Board<'_, Stage>,
	root: &Path,
	pending: &[&Pending],
	source: &Source<'_>,
	err: &mut (dyn Write + Send),
	fold: &mut dyn FnMut(&Incremental, &mut dyn Write) -> miette::Result<()>,
) -> miette::Result<()> {
	let downloading = board.start(Stage::Download)?;
	let verifying = board.start(Stage::Verify)?;
	let unpacking = board.start(Stage::Unpack)?;
	let folding = board.start(Stage::Fold)?;
	let writer = Mutex::new(err);

	dump::each(
		&dump::Mirror::of(source),
		&mut Shared::new(&writer),
		source.keep,
		root,
		pending,
		&dump::Bar {
			downloading: &downloading,
			verifying: &verifying,
			unpacking: &unpacking,
			folding: &folding,
		},
		&mut |incremental| fold(incremental, &mut Shared::new(&writer)),
	)
}
