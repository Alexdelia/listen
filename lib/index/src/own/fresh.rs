use std::io::Write;

use crate::{
	decide::Decide,
	dump::{self, Pending},
	index::Gap,
};

use super::{
	fold, listened_as::listened_as, notice::counts_unreadable, scan::Play, source::Source,
	unpacked::stamped,
};

const STANDING: &str = "the counts as they stand";
const PUBLISHED: &str = "incremental dump published since those counts were read";

#[derive(Debug)]
pub struct Fold {
	pub covered: i64,
	pub gap: Vec<Gap>,
	pub play: Vec<Play>,
	pub reached: String,
	pub through: u32,
}

pub fn fresh(
	username: &str,
	reached: &str,
	through: Option<u32>,
	source: &Source<'_>,
	err: &mut (dyn Write + Send),
	decide: &dyn Decide,
	on_fold: &mut dyn FnMut(Fold) -> miette::Result<()>,
) -> miette::Result<()> {
	let Some(own) = listened_as(source, err, username)? else {
		return Ok(());
	};

	if !stamped(reached) {
		counts_unreadable(err, reached)?;
		return Ok(());
	}

	let Some(published) = dump::listed(err, dump::pending(source.run, reached, through), STANDING)?
	else {
		return Ok(());
	};
	let pending: Vec<&Pending> = published.iter().collect();

	if pending.is_empty() || !dump::offered(err, &pending, PUBLISHED, decide)? {
		return Ok(());
	}

	fold::run(source, err, &pending, own, reached, on_fold)
}
