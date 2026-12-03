use std::{fs, path::Path};

use listen_terminal::Complaint;
use miette::{IntoDiagnostic as _, WrapErr as _};

use super::keep;

pub(super) const EXT: &str = "writing";

pub(super) fn write(
	into: &Path,
	produce: impl FnOnce(&Path) -> miette::Result<()>,
) -> miette::Result<()> {
	let partial = into.with_extension(EXT);

	if let Err(failure) = produce(&partial) {
		drop(keep::discard(&mut Complaint, &partial, keep::requested()));
		return Err(failure);
	}

	fs::rename(&partial, into)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot move into {}", into.display()))?;

	Ok(())
}
