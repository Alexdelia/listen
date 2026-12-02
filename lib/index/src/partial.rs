use std::{fs, path::Path};

use miette::{IntoDiagnostic, WrapErr};

use super::keep;

pub(super) const EXT: &str = "writing";

pub(super) fn write(
	into: &Path,
	produce: impl FnOnce(&Path) -> miette::Result<()>,
) -> miette::Result<()> {
	let partial = into.with_extension(EXT);

	if let Err(e) = produce(&partial) {
		let _ = keep::discard(&partial);
		return Err(e);
	}

	fs::rename(&partial, into)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot move into {}", into.display()))?;

	Ok(())
}
