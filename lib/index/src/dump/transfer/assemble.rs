use std::{fs, io, path::Path};

use miette::{IntoDiagnostic as _, WrapErr as _, miette};

use super::part::{self, Part};

pub(super) fn pulled(archive: &Path, part_list: &[Part], size: u64) -> miette::Result<()> {
	let assembling = part::beside(archive, ".assembling");
	let mut out = fs::OpenOptions::new()
		.write(true)
		.create(true)
		.truncate(true)
		.open(&assembling)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot open {}", assembling.display()))?;

	for part in part_list {
		let mut source = fs::File::open(&part.path)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot open {}", part.path.display()))?;

		let _copied = io::copy(&mut source, &mut out)
			.into_diagnostic()
			.wrap_err_with(|| format!("cannot append {}", part.path.display()))?;
	}

	out.sync_data()
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot sync {}", assembling.display()))?;

	let assembled = out
		.metadata()
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot measure {}", assembling.display()))?
		.len();

	if assembled != size {
		drop(fs::remove_file(&assembling));

		return Err(short(archive, assembled, size));
	}

	fs::rename(&assembling, archive)
		.into_diagnostic()
		.wrap_err_with(|| format!("cannot name {} the archive", assembling.display()))?;

	for part in part_list {
		drop(fs::remove_file(&part.path));
	}

	Ok(())
}

fn short(archive: &Path, assembled: u64, size: u64) -> miette::Report {
	miette!(
		help = "run it again, the transfer resumes where it stopped",
		"the parts beside {} hold {assembled} of {size} bytes",
		archive.display()
	)
}
