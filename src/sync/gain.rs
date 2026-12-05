use std::{
	fs,
	num::NonZeroUsize,
	path::{Path, PathBuf},
	sync::{Mutex, PoisonError},
	thread, vec,
};

use listen_process::{Call, Run};
use miette::{IntoDiagnostic as _, WrapErr as _, bail, miette};

const PROGRAM: &str = "rsgain";
const REPLAY_GAIN_2_REFERENCE: &str = "--loudness=-18";

pub(super) fn ready(run: &dyn Run) -> miette::Result<()> {
	run.output(&Call::new(PROGRAM).argument("--version"))
		.map(drop)
		.map_err(|error| {
			miette!(
				help = "enter the dev shell (nix develop, or direnv reload), which provides it",
				"cannot run {PROGRAM}\n{error}"
			)
		})
}

pub(super) fn write(run: &dyn Run, path: &Path) -> miette::Result<()> {
	let hidden = hidden_sibling(path)?;

	let _: u64 = fs::copy(path, &hidden)
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to copy {} to {}", path.display(), hidden.display()))?;

	if let Err(error) = tag(run, &hidden) {
		drop(fs::remove_file(&hidden));
		return Err(error.wrap_err(format!(
			"failed to write the replaygain of {}",
			path.display()
		)));
	}

	moved_over(&hidden, path)
}

pub(super) fn hidden_sibling(path: &Path) -> miette::Result<PathBuf> {
	let Some(name) = path.file_name() else {
		bail!("{} names no file", path.display());
	};

	Ok(path.with_file_name(format!(".{}", name.to_string_lossy())))
}

pub(super) fn moved_over(hidden: &Path, path: &Path) -> miette::Result<()> {
	fs::rename(hidden, path)
		.into_diagnostic()
		.wrap_err_with(|| {
			format!(
				"failed to move {} onto {}",
				hidden.display(),
				path.display()
			)
		})
}

fn tag(run: &dyn Run, file: &Path) -> miette::Result<()> {
	let output = run
		.output(
			&Call::new(PROGRAM)
				.argument_list(["custom", "--tagmode=i", REPLAY_GAIN_2_REFERENCE, "--quiet"])
				.argument(file),
		)
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to execute {PROGRAM}"))?;

	if output.status.success() {
		return Ok(());
	}

	Err(miette!(
		"{PROGRAM} failed on {file}\n{stderr}",
		file = file.display(),
		stderr = console::strip_ansi_codes(&String::from_utf8_lossy(&output.stderr)).trim()
	))
}

pub(super) fn each(
	run: &dyn Run,
	path_list: Vec<PathBuf>,
	done: impl Fn(miette::Result<()>) + Sync,
) {
	let queue = Mutex::new(path_list.into_iter());

	thread::scope(|scope| {
		for _ in 0..worker() {
			drop(scope.spawn(|| {
				while let Some(path) = next(&queue) {
					done(write(run, &path));
				}
			}));
		}
	});
}

fn next(queue: &Mutex<vec::IntoIter<PathBuf>>) -> Option<PathBuf> {
	queue.lock().unwrap_or_else(PoisonError::into_inner).next()
}

fn worker() -> usize {
	thread::available_parallelism().map_or(1, NonZeroUsize::get)
}
