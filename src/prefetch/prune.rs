use std::{
	fs, io,
	path::Path,
	time::{Duration, SystemTime},
};

use listen_clock::Clock;
use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::library::file::listed;

use super::{Prefetch, removal::remove_if_present, store::PARTIAL};

const PRUNE_AFTER: Duration = Duration::from_hours(30 * 24);

pub(super) fn prune(prefetch: &Prefetch, clock: &dyn Clock) -> miette::Result<()> {
	let Some(cutoff) = clock.system().checked_sub(PRUNE_AFTER) else {
		return Ok(());
	};

	prune_in(&prefetch.dir, cutoff)?;
	prune_in(&prefetch.dir.join(PARTIAL), cutoff)
}

fn prune_in(dir: &Path, cutoff: SystemTime) -> miette::Result<()> {
	if !dir.is_dir() {
		return Ok(());
	}

	for path in listed(dir)? {
		let modified = file_modified(&path)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot inspect {}", path.display()))?;

		if modified.is_some_and(|at| at < cutoff) {
			remove_if_present(&path)?;
		}
	}

	Ok(())
}

fn file_modified(path: &Path) -> io::Result<Option<SystemTime>> {
	match fs::metadata(path) {
		Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
		Err(error) => Err(error),
		Ok(metadata) if !metadata.is_file() => Ok(None),
		Ok(metadata) => metadata.modified().map(Some),
	}
}
