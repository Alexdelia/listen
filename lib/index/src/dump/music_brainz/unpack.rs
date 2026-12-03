use std::{
	fs, io,
	path::{Path, PathBuf},
	process::ExitStatus,
};

use indicatif::ProgressBar;
use listen_process::{Call, Run, Stream};
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use super::{
	super::super::progress,
	archive::{self, NAME as ARCHIVE},
};

const TAR: &str = "tar";

const TABLE: [&str; 2] = ["artist", "l_artist_artist"];

pub(super) fn unpack(run: &dyn Run, root: &Path, bar: &ProgressBar) -> miette::Result<PathBuf> {
	let into = root.join("mb");
	fs::create_dir_all(&into)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot create {}", into.display()))?;

	extracted(run, &extraction(&into), &archive::path(root), bar)?;

	for table in TABLE {
		if !into.join(table).exists() {
			return Err(miette!("{table} is not in {ARCHIVE}"));
		}
	}

	Ok(into)
}

fn extraction(into: &Path) -> Call {
	Call::new(TAR)
		.argument_list([
			"--extract",
			"--bzip2",
			"--file",
			"-",
			"--directory",
			&into.to_string_lossy(),
			"--strip-components=1",
			"--wildcards",
		])
		.argument_list(TABLE.iter().map(|table| format!("*/{table}")))
		.stdin(Stream::Piped)
		.stdout(Stream::Null)
		.stderr(Stream::Piped)
}

fn extracted(run: &dyn Run, call: &Call, archive: &Path, bar: &ProgressBar) -> miette::Result<()> {
	let mut child = run
		.spawn(call)
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to execute {TAR}"))?;

	let reading = progress::complaint(child.stderr());

	let file = fs::File::open(archive)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot open {}", archive.display()))?;
	let fed = child.stdin().map_or(Ok(0), |mut sink| {
		io::copy(&mut bar.wrap_read(file), &mut sink)
	});

	let status = child
		.wait()
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to wait on {TAR}"))?;

	let said = reading.map_or_else(String::new, |read| read.join().unwrap_or_default());

	unpacked(status, fed, &said)
}

pub(super) fn unpacked(
	status: ExitStatus,
	fed: io::Result<u64>,
	complaint: &str,
) -> miette::Result<()> {
	if !status.success() {
		return Err(miette!("{TAR} could not unpack {ARCHIVE}\n{complaint}"));
	}

	fed.map(drop)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot feed {ARCHIVE} to {TAR}"))
}
