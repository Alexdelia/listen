use std::process::Command;

use miette::miette;

pub(super) const PROGRAM: &str = "rsync";

pub(super) fn ran(argument: &[&str], attempt: &str, url: &str) -> miette::Result<Vec<u8>> {
	let out = Command::new(PROGRAM)
		.args(argument)
		.output()
		.map_err(|e| missing_rsync(&e.to_string()))?;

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
