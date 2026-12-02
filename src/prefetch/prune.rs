use std::{
	fs, io,
	path::Path,
	time::{Duration, SystemTime},
};

use miette::{IntoDiagnostic, WrapErr};

use super::{Prefetch, store::PARTIAL};

const PRUNE_AFTER: Duration = Duration::from_hours(30 * 24);

impl Prefetch {
	pub(crate) fn prune(&self) -> miette::Result<()> {
		let Some(cutoff) = SystemTime::now().checked_sub(PRUNE_AFTER) else {
			return Ok(());
		};

		prune_in(&self.dir, cutoff)?;
		prune_in(&self.dir.join(PARTIAL), cutoff)
	}
}

fn prune_in(dir: &Path, cutoff: SystemTime) -> miette::Result<()> {
	if !dir.is_dir() {
		return Ok(());
	}

	for entry in fs::read_dir(dir)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot list {}", dir.display()))?
	{
		let path = entry
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot list {}", dir.display()))?
			.path();
		let metadata = match fs::metadata(&path) {
			Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
			metadata => metadata
				.into_diagnostic()
				.wrap_err_with(|| format!("cannot inspect {}", path.display()))?,
		};

		if !metadata.is_file() {
			continue;
		}

		let modified = metadata
			.modified()
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot inspect {}", path.display()))?;
		if modified < cutoff {
			remove_if_present(&path)?;
		}
	}

	Ok(())
}

pub(super) fn remove_if_present(path: &Path) -> miette::Result<()> {
	match fs::remove_file(path) {
		Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot remove {}", path.display())),
		_ => Ok(()),
	}
}
