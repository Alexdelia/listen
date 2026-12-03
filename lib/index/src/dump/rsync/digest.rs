use std::{
	fs,
	path::Path,
	process::{Command, Output},
};

use console::style;
use listen_terminal::Complaint;
use miette::{IntoDiagnostic, WrapErr, miette};

use super::super::super::progress;

const CHECKSUM_EXT: &str = ".sha256";

const SHA256SUM: &str = "sha256sum";
pub(super) const DIGEST_LEN: usize = 64;

pub(crate) fn checksum(name: &str) -> String {
	format!("{name}{CHECKSUM_EXT}")
}

pub(super) fn verify(dir: &Path, sums: &str) -> miette::Result<()> {
	let path = dir.join(sums);

	if !path.exists() {
		progress::say(
			&mut Complaint,
			format!(
				"{}{}{}",
				style("no ").dim(),
				style(sums).dim().bold(),
				style(" alongside the archive, verification skipped").dim()
			),
		)?;
		return Ok(());
	}

	let published = fs::read_to_string(&path)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {}", path.display()))?;

	let matches = match lone_digest(&published) {
		Some(digest) => archive_digest(dir, digest_owner(sums))?.eq_ignore_ascii_case(digest),
		None => checked_list(dir, sums)?,
	};

	if !matches {
		return Err(corrupt(dir));
	}

	Ok(())
}

pub(super) fn lone_digest(published: &str) -> Option<&str> {
	let digest = published.trim();

	(digest.len() == DIGEST_LEN && digest.chars().all(|c| c.is_ascii_hexdigit())).then_some(digest)
}

pub(super) fn digest_owner(sums: &str) -> &str {
	sums.strip_suffix(CHECKSUM_EXT).unwrap_or(sums)
}

fn archive_digest(dir: &Path, archive: &str) -> miette::Result<String> {
	let out = summed(&[archive], dir)?;

	if !out.status.success() {
		return Err(miette!(
			"{SHA256SUM} could not read {archive}\n{}",
			String::from_utf8_lossy(&out.stderr).trim()
		));
	}

	Ok(String::from_utf8_lossy(&out.stdout)
		.split_whitespace()
		.next()
		.unwrap_or_default()
		.to_string())
}

fn checked_list(dir: &Path, sums: &str) -> miette::Result<bool> {
	Ok(summed(&["--check", "--ignore-missing", sums], dir)?
		.status
		.success())
}

fn summed(argument: &[&str], dir: &Path) -> miette::Result<Output> {
	Command::new(SHA256SUM)
		.args(argument)
		.current_dir(dir)
		.output()
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to execute {SHA256SUM}"))
}

fn corrupt(dir: &Path) -> miette::Report {
	miette!(
		help = format!("delete it under {} and run again", dir.display()),
		"a downloaded archive does not match its published checksum"
	)
}
