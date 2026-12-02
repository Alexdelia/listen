use std::{
	collections::HashMap,
	path::Path,
	process::Command,
	time::{SystemTime, UNIX_EPOCH},
};

use miette::{IntoDiagnostic, WrapErr, miette};

use crate::declaration::Source;

const COMMIT_TIMESTAMP_FORMAT: &str = "--format=%ct";
const SOURCE_PREFIX: &str = "s: \"";
pub(super) const SECOND_PER_DAY: u64 = 60 * 60 * 24;

pub(super) type Age = HashMap<Source, u64>;

pub(super) fn days_since_added(path: &Path) -> miette::Result<Age> {
	let output = Command::new("git")
		.arg("log")
		.arg("--reverse")
		.arg(COMMIT_TIMESTAMP_FORMAT)
		.arg("-p")
		.arg("--")
		.arg(path)
		.output()
		.into_diagnostic()
		.wrap_err("failed to execute git log")?;

	if !output.status.success() {
		return Err(miette!(
			"git log failed for {path}\n{err}",
			path = path.to_string_lossy(),
			err = String::from_utf8_lossy(&output.stderr)
		));
	}

	Ok(parse_log(&String::from_utf8_lossy(&output.stdout), now()?))
}

pub(super) fn days_since(timestamp: i64) -> miette::Result<u64> {
	let timestamp = u64::try_from(timestamp).unwrap_or_default();

	Ok(now()?.saturating_sub(timestamp) / SECOND_PER_DAY)
}

fn now() -> miette::Result<u64> {
	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|d| d.as_secs())
		.into_diagnostic()
		.wrap_err("system clock is before the unix epoch")
}

pub(super) fn parse_log(log: &str, now: u64) -> Age {
	let mut age = Age::new();
	let mut days = 0;
	let mut removed: Vec<(String, Source)> = Vec::new();

	for line in log.lines() {
		if let Some(timestamp) = commit_timestamp(line) {
			days = now.saturating_sub(timestamp) / SECOND_PER_DAY;
			removed.clear();
		} else if let Some(deleted) = line.strip_prefix('-') {
			if let Some(entry) = split_source(deleted) {
				removed.push(entry);
			}
		} else if let Some(added) = line.strip_prefix('+')
			&& let Some((rest, mbid)) = split_source(added)
		{
			let inherited = replaced(&mut removed, &rest)
				.and_then(|old| age.get(&old).copied())
				.unwrap_or(days);

			age.entry(mbid).or_insert(inherited);
		}
	}

	age
}

fn replaced(removed: &mut Vec<(String, Source)>, rest: &str) -> Option<Source> {
	let i = removed.iter().position(|(r, _)| r == rest)?;

	Some(removed.remove(i).1)
}

fn commit_timestamp(line: &str) -> Option<u64> {
	if line.is_empty() || !line.bytes().all(|b| b.is_ascii_digit()) {
		return None;
	}

	line.parse().ok()
}

pub(super) fn split_source(content: &str) -> Option<(String, Source)> {
	if content.trim_start().starts_with("//") {
		return None;
	}

	let start = content.find(SOURCE_PREFIX)? + SOURCE_PREFIX.len();
	let end = start + content[start..].find('"')?;

	Some((
		[&content[..start], &content[end..]].concat(),
		content[start..end].parse().ok()?,
	))
}
