use listen_process::Run;

use super::{
	super::{listen, rsync, stamp},
	url::{SUFFIX, module_url, pattern},
};

pub(crate) struct Pending {
	pub archive: String,
	pub name: String,
	pub number: u32,
	pub reach: u64,
	pub size: u64,
}

impl Pending {
	pub(crate) fn past(&self, reached: u64, through: Option<u32>) -> bool {
		through.map_or(self.reach > reached, |last| self.number > last)
	}
}

pub(crate) fn pending(
	run: &dyn Run,
	covered: &str,
	through: Option<u32>,
) -> miette::Result<Vec<Pending>> {
	let reached = stamp::reach(covered)?;

	Ok(chained(
		&rsync::beneath(run, &module_url(), &pattern())?,
		reached,
		through,
	))
}

pub(super) fn chained(listed: &[rsync::Entry], reached: u64, through: Option<u32>) -> Vec<Pending> {
	let mut found: Vec<Pending> = listed
		.iter()
		.filter_map(pending_of)
		.filter(|pending| pending.past(reached, through))
		.collect();

	found.sort_by_key(|pending| pending.number);

	found
}

pub(super) fn pending_of(entry: &rsync::Entry) -> Option<Pending> {
	let (name, archive) = entry.name.split_once('/')?;
	let published = stamp::published(name, listen::PREFIX, SUFFIX)?;

	Some(Pending {
		number: published.number,
		reach: published.reach,
		name: name.to_owned(),
		archive: archive.to_owned(),
		size: entry.size,
	})
}
