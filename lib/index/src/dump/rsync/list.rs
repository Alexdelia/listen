use miette::miette;

use super::program::ran;

pub(crate) struct Entry {
	pub name: String,
	pub size: u64,
}

pub(crate) fn list(url: &str) -> miette::Result<Vec<Entry>> {
	listed(&["--list-only", url], url)
}

pub(crate) fn beneath(url: &str, pattern: &str) -> miette::Result<Vec<Entry>> {
	listed(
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

pub(crate) fn biggest(url: &str, ext: &str) -> miette::Result<Entry> {
	list(url)?
		.into_iter()
		.filter(|entry| entry.name.ends_with(ext))
		.max_by_key(|entry| entry.size)
		.ok_or_else(|| miette!("no {ext} inside {url}"))
}

fn listed(argument: &[&str], url: &str) -> miette::Result<Vec<Entry>> {
	let out = ran(argument, "list", url)?;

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
		name: name.to_string(),
		size,
	})
}
