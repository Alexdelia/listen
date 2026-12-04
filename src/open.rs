use listen_process::{Call, Run, Stream};
use miette::{IntoDiagnostic as _, WrapErr as _, miette};

pub(crate) fn open(run: &dyn Run, url: &str) -> miette::Result<()> {
	let status = run
		.status(
			&Call::new("xdg-open")
				.argument(url)
				.stdout(Stream::Null)
				.stderr(Stream::Null),
		)
		.into_diagnostic()
		.wrap_err("failed to execute xdg-open")?;

	if !status.success() {
		return Err(miette!("xdg-open could not open {url} ({status})"));
	}

	Ok(())
}
