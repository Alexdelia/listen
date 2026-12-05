use std::path::PathBuf;

use crate::sync::filter::{GroupedEntry, SyncEntry};

#[derive(Default, Clone, Copy)]
pub(in crate::sync) struct Count {
	pub fetch: usize,
	pub gain: usize,
	pub playlist: usize,
	pub rating: usize,
	pub remove: usize,
}

impl Count {
	pub(in crate::sync) fn of(
		sync: &GroupedEntry<SyncEntry>,
		ungained: Option<&[PathBuf]>,
		rating: usize,
	) -> Self {
		Self {
			fetch: sync.fs.add.len(),
			gain: ungained.map_or(0, |path_list| {
				sync.fs.add.len().saturating_add(path_list.len())
			}),
			playlist: sync.quality.len().saturating_add(sync.playlist.len()),
			rating,
			remove: sync.fs.remove.len(),
		}
	}
}
