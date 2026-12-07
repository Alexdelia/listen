use std::{
	fs, io,
	path::{Path, PathBuf},
};

use listen_cache::json;
use miette::{IntoDiagnostic as _, WrapErr as _};
use serde::{Deserialize, Serialize};

use super::SCOPE;

const FILE: &str = "musicbrainz-refresh-token";

pub(super) enum Kept {
	Nothing,
	Outscoped,
	Refresh(String),
}

#[derive(Deserialize, Serialize)]
pub(super) struct Stored {
	pub refresh: String,
	pub scope: String,
}

pub(super) fn kept(stored: Option<Stored>, superseded: bool) -> Kept {
	match stored {
		Some(found) if found.scope == SCOPE => Kept::Refresh(found.refresh),
		Some(_) => Kept::Outscoped,
		None if superseded => Kept::Outscoped,
		None => Kept::Nothing,
	}
}

pub(super) fn path(root: &Path) -> PathBuf {
	superseded_path(root).with_extension(json::EXT)
}

fn remove_if_present(path: &Path) -> miette::Result<()> {
	match fs::remove_file(path) {
		Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot remove {}", path.display())),
		_ => Ok(()),
	}
}

pub(super) fn store(root: &Path, refresh_token: &str) -> miette::Result<()> {
	json::write(
		&path(root),
		&Stored {
			refresh: refresh_token.to_owned(),
			scope: SCOPE.to_owned(),
		},
	)?;

	remove_if_present(&superseded_path(root))
}

pub(super) fn stored(root: &Path) -> miette::Result<Kept> {
	Ok(kept(
		json::read::<Stored>(&path(root))?,
		superseded_path(root).exists(),
	))
}

pub(super) fn superseded_path(root: &Path) -> PathBuf {
	root.join(FILE)
}
