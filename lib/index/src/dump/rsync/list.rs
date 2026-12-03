use listen_process::Run;
use miette::miette;

use super::program::ran;

pub(crate) struct Entry {
	pub name: String,
	pub size: u64,
}

pub(crate) fn list(run: &dyn Run, url: &str) -> miette::Result<Vec<Entry>> {
	listed(run, &["--list-only", url], url)
}

pub(crate) fn beneath(run: &dyn Run, url: &str, pattern: &str) -> miette::Result<Vec<Entry>> {
	listed(
		run,
		&[
			"--list-only",
			"--recursive",
			"--include=*/",
			&format!("--include={pattern}"),
			"--exclude=*",
			url,
		],
		url,
	)
}

pub(crate) fn biggest(run: &dyn Run, url: &str, ext: &str) -> miette::Result<Entry> {
	list(run, url)?
		.into_iter()
		.filter(|entry| entry.name.ends_with(ext))
		.max_by_key(|entry| entry.size)
		.ok_or_else(|| miette!("no {ext} inside {url}"))
}

fn listed(run: &dyn Run, argument: &[&str], url: &str) -> miette::Result<Vec<Entry>> {
	let out = ran(run, argument, "list", url)?;

	Ok(String::from_utf8_lossy(&out)
		.lines()
		.filter_map(parse)
		.collect())
}

pub(super) fn parse(line: &str) -> Option<Entry> {
	let mut field = line.split_whitespace();
	let _mode = field.next()?;
	let size = field.next()?.replace(',', "").parse().ok()?;
	let _date = field.next()?;
	let _time = field.next()?;
	let name = field.next()?;

	if name == "." || name == ".." {
		return None;
	}

	Some(Entry {
		name: name.to_owned(),
		size,
	})
}
