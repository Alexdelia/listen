use std::{
	collections::{HashMap, HashSet},
	hash::Hash,
};

use crate::declaration::Source;

use super::SyncEntry;

pub(super) fn grouped<K>(existing: HashMap<K, HashSet<Source>>, remove: &mut HashMap<K, SyncEntry>)
where
	K: Eq + Hash,
{
	Iterator::for_each(existing.into_iter(), |(key, set)| {
		remove.entry(key).or_default().remove.extend(set);
	});
}
