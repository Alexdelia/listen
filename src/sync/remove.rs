use std::path::Path;

use miette::{IntoDiagnostic as _, WrapErr as _};
use smol::{channel::Sender, fs::remove_file};

use crate::{declaration::Source, library};

use super::channel::{Action, Status, report};

pub(super) async fn remove(dir: &Path, sync: &[Source], tx: Sender<Status>) {
	for entry in sync {
		let path = library::recording::path_in(dir, *entry);

		let status = remove_file(&path)
			.await
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot remove {}", path.display()));

		report(&tx, Action::RemoveFile, status).await;
	}
}
