use std::cmp::Reverse;

use listen_process::Run;

use super::super::{listen, rsync, stamp};

const MODULE: &str = "listenbrainz/incremental";
const SUFFIX: &str = "-incremental";
const ARCHIVE: &str = "listenbrainz-listens-dump-";
const EXT: &str = ".tar.zst";
const AT_MOST: usize = 1;

pub(super) struct Published {
	pub reach: u64,
	pub size: u64,
	pub url: String,
}

pub(super) fn unread(published: &Published, past: Option<u64>) -> bool {
	past.is_none_or(|reach| published.reach > reach)
}

pub(super) fn latest(run: &dyn Run, over: &str) -> miette::Result<Vec<Published>> {
	let url = format!("{host}/{MODULE}/", host = rsync::HOST);

	let mut found: Vec<Published> = rsync::beneath(run, &url, &format!("{ARCHIVE}*{SUFFIX}{EXT}"))?
		.iter()
		.filter_map(|entry| published_of(entry, over))
		.collect();

	found.sort_by_key(|published| Reverse(published.reach));
	found.truncate(AT_MOST);

	Ok(found)
}

pub(super) fn published_of(entry: &rsync::Entry, over: &str) -> Option<Published> {
	let (dir, archive) = entry.name.split_once('/')?;

	Some(Published {
		reach: stamp::published(dir, listen::PREFIX, SUFFIX)?.reach,
		url: format!("{over}/{MODULE}/{dir}/{archive}"),
		size: entry.size,
	})
}
