use std::path::Path;

use listen_clock::Clock;
use listen_process::{Call, Run};
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use super::{
	history::{Age, parse_log},
	since::now,
};

const COMMIT_TIMESTAMP_FORMAT: &str = "--format=%ct";

pub(in crate::outlier) fn days_since_added(
	run: &dyn Run,
	clock: &dyn Clock,
	path: &Path,
) -> miette::Result<Age> {
	let output = run
		.output(
			&Call::new("git")
				.argument_list(["log", "--reverse", COMMIT_TIMESTAMP_FORMAT, "-p", "--"])
				.argument(path),
		)
		.into_diagnostic()
		.wrap_err("failed to execute git log")?;

	if !output.status.success() {
		return Err(miette!(
			"git log failed for {path}\n{err}",
			path = path.to_string_lossy(),
			err = String::from_utf8_lossy(&output.stderr)
		));
	}

	Ok(parse_log(
		&String::from_utf8_lossy(&output.stdout),
		now(clock)?,
	))
}
