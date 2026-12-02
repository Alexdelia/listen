use std::{fs, path::Path};

use console::style;
use miette::{IntoDiagnostic, WrapErr};

use super::progress;

const KEEP: &str = "DECLARATIVE_LISTEN_KEEP";

pub(super) fn requested() -> bool {
	if cfg!(test) {
		return by_test();
	}

	listen_cache::flag::enabled(KEEP)
}

#[cfg(not(test))]
const fn by_test() -> bool {
	false
}

#[cfg(test)]
thread_local! {
	static REQUESTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn by_test() -> bool {
	REQUESTED.with(std::cell::Cell::get)
}

#[cfg(test)]
pub(super) struct Requested;

#[cfg(test)]
impl Drop for Requested {
	fn drop(&mut self) {
		REQUESTED.with(|requested| requested.set(false));
	}
}

#[cfg(test)]
#[must_use]
pub(super) fn request() -> Requested {
	REQUESTED.with(|requested| requested.set(true));

	Requested
}

pub(super) fn discard(path: &Path) -> miette::Result<()> {
	if !path.exists() {
		return Ok(());
	}

	if requested() {
		announce(path);
		return Ok(());
	}

	removed(path)
}

pub(super) fn removed(path: &Path) -> miette::Result<()> {
	if path.is_dir() {
		fs::remove_dir_all(path)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot remove {}", path.display()))?;
	} else if path.is_file() {
		fs::remove_file(path)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot remove {}", path.display()))?;
	}

	Ok(())
}

fn announce(path: &Path) {
	progress::say(format!(
		"{}{}",
		style(format!("{KEEP} is set, keeping ")).dim(),
		style(path.display()).dim().bold().yellow()
	));
}
