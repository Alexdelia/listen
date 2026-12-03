use console::style;
use listen_process::System;
use listen_terminal::Complaint;

use crate::{
	decide::Decide,
	dump::{self, Pending},
	index::{self, Gap},
	progress,
};

use super::{fold, listened_as::listened_as, scan::Play, unpacked::stamped};

const STANDING: &str = "the counts as they stand";
const PUBLISHED: &str = "incremental dump published since those counts were read";

pub struct Fold {
	pub reached: String,
	pub through: u32,
	pub covered: i64,
	pub play: Vec<Play>,
	pub gap: Vec<Gap>,
}

pub fn fresh(
	username: &str,
	reached: &str,
	through: Option<u32>,
	decide: &dyn Decide,
	keep: &mut impl FnMut(Fold) -> miette::Result<()>,
) -> miette::Result<()> {
	let dir = index::dir()?;

	let Some(own) = listened_as(&dir, username)? else {
		return Ok(());
	};

	if !stamped(reached) {
		unreadable(reached)?;
		return Ok(());
	}

	let Some(pending) = dump::listed(
		&mut Complaint,
		dump::pending(&System, reached, through),
		STANDING,
	)?
	else {
		return Ok(());
	};
	let pending: Vec<&Pending> = pending.iter().collect();

	if pending.is_empty() || !dump::offered(&mut Complaint, &pending, PUBLISHED, decide)? {
		return Ok(());
	}

	let root = dump::root(&listen_cache::root()?)?;
	dump::room(&root, &pending, dump::AT_ONCE)?;

	fold::run(
		&index::session::of(&dir)?,
		&root,
		&pending,
		own,
		reached,
		keep,
	)
}

fn unreadable(reached: &str) -> miette::Result<()> {
	progress::say(
		&mut Complaint,
		format!(
			"{}{}{}{}{}",
			style("the counts stop at ").yellow(),
			style(reached).bold().yellow(),
			style(
				", which is no timestamp to hold a dump against, \
		nothing is folded onto them, "
			)
			.yellow(),
			style("--refresh").bold().yellow(),
			style(" reads the dump up again to clear it").yellow()
		),
	)
}
