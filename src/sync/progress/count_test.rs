use std::{collections::HashMap, path::PathBuf};

use crate::sync::{
	filter::{GroupedEntry, SyncEntry},
	progress::Count,
	test_support::source,
};

fn sync() -> GroupedEntry<SyncEntry> {
	GroupedEntry {
		fs: SyncEntry {
			add: vec![source(1), source(2)],
			remove: vec![source(3)],
		},
		playlist: HashMap::from([(String::from("named"), SyncEntry::default())]),
		quality: HashMap::from([(1, SyncEntry::default()), (2, SyncEntry::default())]),
	}
}

#[test]
fn every_stage_counts_what_it_has_to_do() {
	let count = Count::of(&sync(), Some(&[PathBuf::from("kept.mp3")]), 7);

	assert_eq!(
		[
			count.fetch,
			count.gain,
			count.playlist,
			count.rating,
			count.remove
		],
		[2, 3, 3, 7, 1]
	);
}

#[test]
fn nothing_is_gained_when_gain_is_not_ready() {
	assert_eq!(Count::of(&sync(), None, 0).gain, 0);
}
