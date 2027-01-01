use std::{
	fs,
	io::{self, Write},
	path::Path,
};

use console::style;
use listen_cache::flag;
use miette::{IntoDiagnostic as _, WrapErr as _};

use super::progress;

const KEEP: &str = "DECLARATIVE_LISTEN_KEEP";

#[must_use = "asking keeps nothing, the caller passes the answer on to what discards"]
pub fn requested() -> bool {
	flag::enabled(KEEP)
}

pub(super) fn discard(err: &mut dyn Write, path: &Path, keep: bool) -> miette::Result<()> {
	if !path.exists() {
		return Ok(());
	}

	if keep {
		return announce(err, path);
	}

	removed(path)
}

pub(super) fn removed(path: &Path) -> miette::Result<()> {
	removal(path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot remove {}", path.display()))
}

fn announce(err: &mut dyn Write, path: &Path) -> miette::Result<()> {
	progress::say(
		err,
		format!(
			"{}{}",
			style(format!("{KEEP} is set, keeping ")).dim(),
			style(path.display()).dim().bold().yellow()
		),
	)
}

fn removal(path: &Path) -> io::Result<()> {
	if path.is_dir() {
		fs::remove_dir_all(path)
	} else if path.is_file() {
		fs::remove_file(path)
	} else {
		Ok(())
	}
}
