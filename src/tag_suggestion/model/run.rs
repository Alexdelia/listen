use std::{collections::HashMap, io, path::Path, process::Output};

use listen_process::{Call, Run};
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use crate::{bar, tag_suggestion::screen::Screen};

pub(super) fn scores(
	program: &Path,
	audio: &Path,
	weights: &Path,
	runner: &dyn Run,
	screen: &Screen,
) -> miette::Result<HashMap<String, f32>> {
	screen
		.bar(|target| bar::spinner("genre", "cyan", target))
		.map_or_else(Err, |spinner| {
			let ran = runner.output(&Call::new(program).argument(audio).argument(weights));
			spinner.finish_and_clear();

			parsed(program, audio, ran)
		})
}

fn parsed(
	program: &Path,
	audio: &Path,
	ran: io::Result<Output>,
) -> miette::Result<HashMap<String, f32>> {
	let output = ran
		.into_diagnostic()
		.wrap_err_with(|| format!("failed to execute {}", program.display()))?;

	if !output.status.success() {
		return Err(miette!(
			"failed to score {audio}\n{stderr}",
			audio = audio.display(),
			stderr = String::from_utf8_lossy(&output.stderr).trim()
		));
	}

	serde_json::from_slice(&output.stdout).map_err(|error| {
		miette!(
			"unreadable scores from {program}\n{error}",
			program = program.display()
		)
	})
}
