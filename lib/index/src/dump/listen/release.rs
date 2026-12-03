use std::{fs, io::Write, path::Path};

use console::style;

use super::{
	super::super::{keep, progress},
	Listen,
};

pub(crate) fn discard(err: &mut dyn Write, listen: &Listen, keep: bool) -> miette::Result<()> {
	if !listen.dir.is_dir() {
		return Ok(());
	}

	if !keep {
		progress::say(
			err,
			format!(
				"{}{}{}",
				style("index built, releasing its ").dim(),
				style(progress::bytes(weight(&listen.dir)))
					.dim()
					.bold()
					.yellow(),
				style(" dump").dim()
			),
		)?;
	}

	keep::discard(err, &listen.dir, keep)
}

fn weight(dir: &Path) -> u64 {
	let Ok(read) = fs::read_dir(dir) else {
		return 0;
	};

	read.filter_map(Result::ok)
		.filter_map(|entry| entry.metadata().ok())
		.filter(std::fs::Metadata::is_file)
		.map(|meta| meta.len())
		.sum()
}
