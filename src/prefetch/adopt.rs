use std::{fs, io, path::Path};

use listen_cache::text;
use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::declaration::Source;

use super::{Prefetch, removal::remove_if_present};

pub(super) const COPYING: &str = "copying";

pub(super) type Rename = dyn Fn(&Path, &Path) -> io::Result<()>;

pub(super) fn adopt(
	prefetch: &Prefetch,
	source: Source,
	target: &Path,
	carried: &[String],
) -> miette::Result<bool> {
	let complete = prefetch.complete(source);
	if !complete.is_file() {
		return Ok(false);
	}

	let origin = prefetch.origin(source);
	let Some(fetched_from) = text::read(&origin)? else {
		return Ok(false);
	};
	if !carried.is_empty() && !carried.contains(&fetched_from) {
		return Ok(false);
	}

	listen_cache::prepare(target)?;
	moved(&complete, target, &|from, to| fs::rename(from, to))
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot move into {}", target.display()))
		.and_then(|()| remove_if_present(&origin))
		.map(|()| true)
}

pub(super) fn moved(from: &Path, to: &Path, rename: &Rename) -> io::Result<()> {
	match rename(from, to) {
		Err(error) if error.kind() == io::ErrorKind::CrossesDevices => {
			copied(from, to)?;
			fs::remove_file(from)
		}
		renamed => renamed,
	}
}

pub(super) fn copied(from: &Path, to: &Path) -> io::Result<()> {
	let copying = to.with_extension(COPYING);

	let landed = fs::copy(from, &copying).and_then(|_| fs::rename(&copying, to));
	if landed.is_err() {
		drop(fs::remove_file(&copying));
	}

	landed
}
