use listen_process::{Call, Run};
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

pub(super) fn run(runner: &dyn Run, call: &Call, url: &str) -> miette::Result<()> {
	match runner.output(call) {
		Ok(output) => {
			if output.status.success() {
				return Ok(());
			}

			Err(miette!(
				"failed to download {url}\n{stderr}",
				stderr = String::from_utf8_lossy(&output.stderr)
			))
		}
		Err(error) => Err(error)
			.into_diagnostic()
			.wrap_err_with(|| format!("failed to execute {}", call.program().to_string_lossy())),
	}
}
