use std::{fs, io::Write, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _};

use super::keep;

pub(super) const EXT: &str = "writing";

pub(super) fn write(
	into: &Path,
	keep: bool,
	err: &mut dyn Write,
	produce: impl FnOnce(&Path) -> miette::Result<()>,
) -> miette::Result<()> {
	let partial = into.with_extension(EXT);

	if let Err(failure) = produce(&partial) {
		drop(keep::discard(err, &partial, keep));
		return Err(failure);
	}

	fs::rename(&partial, into)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot move into {}", into.display()))?;

	Ok(())
}
