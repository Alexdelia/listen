use std::{
	collections::{HashMap, HashSet},
	hash::Hash,
};

use crate::declaration::{Entry, Quality, Source};

use super::SyncEntry;

pub(super) fn fs(
	existing: &mut HashSet<Source>,
	add: &mut Vec<Source>,
	kept: &mut Vec<Source>,
	entry: &Entry,
) {
	if existing.remove(&entry.source) {
		kept.push(entry.source);
	} else {
		add.push(entry.source);
	}
}

pub(super) fn quality(
	existing: &mut HashMap<Quality, HashSet<Source>>,
	add: &mut HashMap<Quality, SyncEntry>,
	entry: &Entry,
) {
	for quality in 0..=entry.quality {
		grouped(existing, add, &quality, entry.source);
	}
}

pub(super) fn playlist(
	existing: &mut HashMap<String, HashSet<Source>>,
	add: &mut HashMap<String, SyncEntry>,
	entry: &Entry,
) {
	for playlist in &entry.playlist {
		grouped(existing, add, playlist, entry.source);
	}
}

fn grouped<K>(
	existing: &mut HashMap<K, HashSet<Source>>,
	add: &mut HashMap<K, SyncEntry>,
	key: &K,
	source: Source,
) where
	K: Clone + Eq + Hash,
{
	if existing.get_mut(key).is_some_and(|set| set.remove(&source)) {
		return;
	}

	add.entry(key.clone()).or_default().add.push(source);
}
