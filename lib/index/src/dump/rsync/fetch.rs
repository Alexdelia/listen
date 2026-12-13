use std::{fs, io::Write, path::Path};

use indicatif::ProgressBar;
use listen_process::Run;
use miette::{IntoDiagnostic as _, WrapErr as _};

use super::{
	super::super::{keep, progress},
	host::HOST,
	program::{PROGRAM, ran},
};

const MARKER: &str = "LATEST";

pub(crate) fn pull(run: &dyn Run, url: &str, into: &Path, bar: &ProgressBar) -> miette::Result<()> {
	prepare(into)?;
	bar.inc(held(into, bar.length()));

	progress::rsync(
		run,
		PROGRAM,
		&[
			"--archive",
			"--partial",
			"--info=progress2",
			"--no-inc-recursive",
			url,
			&into.to_string_lossy(),
		],
		bar,
	)
}

pub(crate) fn latest_marker(
	run: &dyn Run,
	err: &mut dyn Write,
	keep: bool,
	module: &str,
	into: &Path,
) -> miette::Result<String> {
	let marker = into.join(MARKER);
	small(run, &format!("{HOST}/{module}/{MARKER}"), &marker)?;

	let name = fs::read_to_string(&marker)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot read {}", marker.display()))?;
	forget(err, keep, into, &[MARKER])?;

	Ok(name.trim().to_owned())
}

pub(super) fn small(run: &dyn Run, url: &str, into: &Path) -> miette::Result<()> {
	prepare(into)?;

	ran(
		run,
		&["--quiet", url, &into.to_string_lossy()],
		"fetch",
		url,
	)
	.map(drop)
}

pub(super) fn forget(
	err: &mut dyn Write,
	keep: bool,
	dir: &Path,
	name_list: &[&str],
) -> miette::Result<()> {
	for name in name_list {
		keep::discard(err, &dir.join(name), keep)?;
	}

	Ok(())
}

fn held(into: &Path, whole: Option<u64>) -> u64 {
	let size = fs::metadata(into).map_or(0, |meta| meta.len());
	let Some(bound) = whole else {
		return size;
	};

	size.min(bound)
}

fn prepare(into: &Path) -> miette::Result<()> {
	let Some(dir) = into
		.parent()
		.filter(|parent| !parent.as_os_str().is_empty())
	else {
		return Ok(());
	};

	fs::create_dir_all(dir)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", dir.display()))?;

	Ok(())
}
