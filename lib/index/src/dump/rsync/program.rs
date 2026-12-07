use listen_process::{Call, Run};
use miette::miette;

pub(super) const PROGRAM: &str = "rsync";

pub(super) fn ran(
	run: &dyn Run,
	argument: &[&str],
	attempt: &str,
	url: &str,
) -> miette::Result<Vec<u8>> {
	let call = Call::new(PROGRAM).argument_list(argument.iter().copied());
	let out = run
		.output(&call)
		.map_err(|reason| missing_rsync(&reason.to_string()))?;

	if !out.status.success() {
		return Err(miette!(
			"{PROGRAM} could not {attempt} {url}\n{}",
			String::from_utf8_lossy(&out.stderr).trim()
		));
	}

	Ok(out.stdout)
}

fn missing_rsync(reason: &str) -> miette::Report {
	miette!(
		help = format!("{PROGRAM} downloads the dump, it comes with the nix dev shell"),
		"failed to execute {PROGRAM}\n{reason}"
	)
}
