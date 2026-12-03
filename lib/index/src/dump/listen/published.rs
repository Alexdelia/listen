use listen_process::System;

use super::super::{rsync, stamp};

pub(super) const MODULE: &str = "listenbrainz/fullexport";
pub(crate) const PREFIX: &str = "listenbrainz-dump-";
const SUFFIX: &str = "-full";

pub(crate) fn newer_than(baseline: &str) -> miette::Result<Option<String>> {
	let built = stamp::reach(baseline)?;

	Ok(newest()?.filter(|name| reaches_past(name, built)))
}

pub(super) fn newest() -> miette::Result<Option<String>> {
	let published = rsync::list(&System, &format!("{host}/{MODULE}/", host = rsync::HOST))?;

	Ok(newest_of(published.into_iter().map(|entry| entry.name)))
}

pub(super) fn reaches_past(name: &str, built: u64) -> bool {
	reaches(name).is_some_and(|reach| reach > built)
}

pub(super) fn newest_of(name: impl Iterator<Item = String>) -> Option<String> {
	name.filter_map(|name| Some((number(&name)?, name)))
		.max()
		.map(|(_, name)| name)
}

pub(super) fn number(name: &str) -> Option<u32> {
	stamp::published(name, PREFIX, SUFFIX).map(|published| published.number)
}

fn reaches(name: &str) -> Option<u64> {
	stamp::published(name, PREFIX, SUFFIX).map(|published| published.reach)
}
