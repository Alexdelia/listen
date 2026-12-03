use std::{
	fs,
	io::Write,
	path::{Path, PathBuf},
};

use console::style;
use miette::{IntoDiagnostic as _, WrapErr as _};

use super::{
	index::{
		self, Meta,
		layout::{RECORDING, RECORDING_ARTIST, RECORDING_LISTENER, USER_LISTEN, USER_STAT},
	},
	keep, progress,
};

pub(super) const LIBRARY: &str = "library";
pub(super) const ARTIST: &str = "artist";
pub(super) const STAT: &str = "stat";

pub(super) const fn published() -> [&'static str; 5] {
	[
		RECORDING,
		RECORDING_ARTIST,
		RECORDING_LISTENER,
		USER_STAT,
		USER_LISTEN,
	]
}

pub(super) fn publish(work: &Path, dir: &Path, meta: &Meta) -> miette::Result<()> {
	index::meta::forget(dir)?;

	for part in published() {
		let built = work.join(part);
		let into = dir.join(part);

		keep::removed(&into)?;
		fs::rename(&built, &into)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot move into {}", into.display()))?;
	}

	index::meta::write(dir, meta)
}

pub(super) fn release(err: &mut dyn Write, work: &Path, keep: bool) -> miette::Result<()> {
	if keep::discard(err, work, keep).is_ok() {
		return Ok(());
	}

	progress::say(
		err,
		format!(
			"{}{}",
			style("work directory kept at ").dim(),
			style(work.display()).dim().bold()
		),
	)
}

pub(super) fn stamped(work: &Path, of: &str) -> Option<String> {
	fs::read_to_string(work.join(of))
		.ok()
		.map(|stamp| stamp.trim().to_owned())
}

pub(super) fn stamp(work: &Path, of: &str, value: &str) -> miette::Result<()> {
	let path = work.join(of);
	fs::write(&path, value)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot write {}", path.display()))?;

	Ok(())
}

pub(super) fn opened(
	dir: &Path,
	name: &str,
	stamp_of: &str,
	value: &str,
) -> miette::Result<PathBuf> {
	let work = dir.join(name);

	if stamped(&work, stamp_of).as_deref() != Some(value) {
		keep::removed(&work)?;
	}

	fs::create_dir_all(&work)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", work.display()))?;
	stamp(&work, stamp_of, value)?;

	Ok(work)
}
