use std::{
	collections::{HashMap, HashSet},
	hash::Hash,
};

use crate::declaration::{Entry, Q, Source};

use super::SyncEntry;

pub(super) fn fs(
	existing: &mut HashSet<Source>,
	add: &mut Vec<Source>,
	kept: &mut Vec<Source>,
	entry: &Entry,
) {
	if existing.remove(&entry.s) {
		kept.push(entry.s);
	} else {
		add.push(entry.s);
	}
}

pub(super) fn quality(
	existing: &mut HashMap<Q, HashSet<Source>>,
	add: &mut HashMap<Q, SyncEntry>,
	entry: &Entry,
) {
	for quality in 0..=entry.q {
		grouped(existing, add, &quality, entry.s);
	}
}

pub(super) fn playlist(
	existing: &mut HashMap<String, HashSet<Source>>,
	add: &mut HashMap<String, SyncEntry>,
	entry: &Entry,
) {
	for playlist in &entry.playlist {
		grouped(existing, add, playlist, entry.s);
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
