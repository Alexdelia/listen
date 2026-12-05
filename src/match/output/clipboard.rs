use listen_process::{Call, Run};
use miette::{IntoDiagnostic as _, WrapErr as _};

pub(super) fn copy(run: &dyn Run, text: &str) -> miette::Result<()> {
	run.status(&Call::new("wl-copy").argument(text))
		.map(drop)
		.into_diagnostic()
		.wrap_err("failed to execute wl-copy")
}
