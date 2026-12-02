use std::{fs, path::Path};

use console::style;

use super::{
	super::super::{keep, progress},
	Listen,
};

pub(crate) fn discard(listen: &Listen) -> miette::Result<()> {
	if !listen.dir.is_dir() {
		return Ok(());
	}

	if !keep::requested() {
		progress::say(format!(
			"{}{}{}",
			style("index built, releasing its ").dim(),
			style(progress::bytes(weight(&listen.dir)))
				.dim()
				.bold()
				.yellow(),
			style(" dump").dim()
		));
	}

	keep::discard(&listen.dir)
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
