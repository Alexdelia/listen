use std::path::Path;

use listen_process::Call;
use miette::miette;

const PROGRAM: &str = "scdl";

pub(super) fn command(
	read_client_id: miette::Result<String>,
	url: &str,
	path: &Path,
) -> miette::Result<Call> {
	let client_id = read_client_id?;
	let parent = path
		.parent()
		.ok_or_else(|| miette!("no parent folder for {}", path.display()))?;
	let stem = path
		.file_stem()
		.ok_or_else(|| miette!("no file stem for {}", path.display()))?;

	Ok(Call::new(PROGRAM).argument_list([
		"--hide-progress",
		"--client-id",
		&client_id,
		"--onlymp3",
		"--extract-artist",
		"--path",
		parent.to_string_lossy().as_ref(),
		"--name-format",
		stem.to_string_lossy().as_ref(),
		"-l",
		url,
	]))
}
