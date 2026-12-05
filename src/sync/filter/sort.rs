use std::collections::HashMap;

use super::SyncEntry;

pub(super) fn grouped<K>(sync: &mut HashMap<K, SyncEntry>) {
	sync.values_mut().for_each(SyncEntry::sort);
}
