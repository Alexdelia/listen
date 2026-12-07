use std::{fs, io, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _};

pub(super) fn remove_if_present(path: &Path) -> miette::Result<()> {
	match fs::remove_file(path) {
		Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot remove {}", path.display())),
		Ok(()) | Err(_) => Ok(()),
	}
}
