pub(in crate::dump) use crate::test_support::archive::archived;

use super::{
	super::{listen, rsync},
	pending::{Pending, pending_of},
	url::{ARCHIVE, EXT, SUFFIX},
};

pub(in crate::dump) const MEBI: u64 = 1 << 20;
pub(in crate::dump) const THREE_MEBI: u64 = 3 << 20;
pub(in crate::dump) const TWO_MEBI: u64 = 1 << 21;

pub(in crate::dump) fn entry(name: &str, size: u64) -> rsync::Entry {
	rsync::Entry {
		name: name.to_owned(),
		size,
	}
}

pub(in crate::dump) fn stamped_entry(stem: &str, size: u64) -> rsync::Entry {
	entry(
		&format!(
			"{prefix}{stem}{SUFFIX}/{ARCHIVE}{stem}{SUFFIX}{EXT}",
			prefix = listen::PREFIX
		),
		size,
	)
}

pub(in crate::dump) fn pending(stem: &str, size: u64) -> Pending {
	pending_of(&stamped_entry(stem, size)).expect("a stamped entry is pending")
}

pub(in crate::dump) fn archive_of(stem: &str) -> String {
	format!("{ARCHIVE}{stem}{SUFFIX}{EXT}")
}
