use std::path::{Path, PathBuf};

use super::super::{
	index::layout::{RECORDING_LISTENER, USER_LISTEN, USER_STAT},
	keep, work,
};

pub(super) use work::{ARTIST, LIBRARY, STAT, publish, release};

pub(super) const DIR: &str = "build";

const DUMP: &str = "dump";
pub(super) const EXCLUDED: &str = "excluded";
const FORMAT: u32 = 4;

pub(super) fn open(dir: &Path, dump: &str) -> miette::Result<PathBuf> {
	work::opened(dir, DIR, DUMP, &format!("{FORMAT} {dump}"))
}

pub(super) fn exclude(work: &Path, own: u32) -> miette::Result<()> {
	let stamp = own.to_string();

	if work::stamped(work, EXCLUDED).as_deref() != Some(stamp.as_str()) {
		for part in pooled() {
			keep::removed(&work.join(part))?;
		}
	}

	work::stamp(work, EXCLUDED, &stamp)
}

const fn pooled() -> [&'static str; 4] {
	[STAT, USER_STAT, USER_LISTEN, RECORDING_LISTENER]
}
