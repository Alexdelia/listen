use std::{io::Write, sync::Mutex};

use crate::{
	Source,
	board::Board,
	dump::{self, Pending, Shared},
	index,
};

use super::{Fold, bar::Started, stage, taken::taken};

pub(super) fn run(
	source: &Source<'_>,
	err: &mut (dyn Write + Send),
	pending: &[&Pending],
	own: u32,
	reached: &str,
	on_fold: &mut dyn FnMut(Fold) -> miette::Result<()>,
) -> miette::Result<()> {
	let root = dump::root(source.cache)?;
	dump::room(&root, pending, dump::AT_ONCE)?;
	let db = index::session::of(&index::dir(source.cache))?;

	Board::of(source.clock, &stage::PLAN, &dump::chain(pending)).map_or_else(Err, |planned| {
		Started::of(&planned).map_or_else(Err, |started| {
			let writer = Mutex::new(err);
			let mut counted_to = reached.to_owned();

			dump::each(
				&dump::Mirror::of(source),
				&mut Shared::new(&writer),
				source.keep,
				&root,
				pending,
				&started.bar(),
				&mut |incremental| {
					let folded = taken(
						&db,
						incremental,
						own,
						&counted_to,
						&mut Shared::new(&writer),
					)?;

					counted_to.clone_from(&folded.reached);

					on_fold(folded)
				},
			)
		})
	})
}
