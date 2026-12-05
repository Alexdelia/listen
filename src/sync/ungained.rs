use std::{
	io::Write,
	path::{Path, PathBuf},
};

use listen_process::Run;
use miette::IntoDiagnostic as _;

use crate::{
	declaration::Source,
	library::{self, recording::path_in},
};

use super::gain;

pub(super) fn ungained(
	run: &dyn Run,
	err: &mut dyn Write,
	recording_dir: &Path,
	kept: Vec<Source>,
) -> miette::Result<Option<Vec<PathBuf>>> {
	match gain::ready(run) {
		Ok(()) => Ok(Some(carrying_none(recording_dir, kept))),
		Err(error) => {
			let shown = format!("{:?}", error.wrap_err("no replaygain is written this run"));
			writeln!(err, "{shown}").into_diagnostic().map(|()| None)
		}
	}
}

fn carrying_none(recording_dir: &Path, kept: Vec<Source>) -> Vec<PathBuf> {
	kept.into_iter()
		.map(|source| path_in(recording_dir, source))
		.filter(|path| !library::gain::carried(path))
		.collect()
}
