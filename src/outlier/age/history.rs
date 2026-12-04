use std::collections::HashMap;

use crate::declaration::Source;

use super::since::SECOND_PER_DAY;

const SOURCE_PREFIX: &str = "s: \"";

pub(in crate::outlier) type Age = HashMap<Source, u64>;

enum Line<'line> {
	Added(&'line str),
	Commit(u64),
	Other,
	Removed(&'line str),
}

struct Removed {
	rest: String,
	source: Source,
}

#[derive(Default)]
struct Reading {
	age: Age,
	days: u64,
	removed: Vec<Removed>,
}

impl<'line> Line<'line> {
	fn of(line: &'line str) -> Self {
		if let Some(timestamp) = commit_timestamp(line) {
			return Self::Commit(timestamp);
		}

		if let Some(content) = line.strip_prefix('-') {
			return Self::Removed(content);
		}

		line.strip_prefix('+').map_or(Self::Other, Self::Added)
	}
}

impl Reading {
	fn add(&mut self, content: &str) {
		let Some((rest, mbid)) = split_source(content) else {
			return;
		};
		let inherited = self
			.replaced(&rest)
			.and_then(|old| self.age.get(&old).copied())
			.unwrap_or(self.days);

		let _: &mut u64 = self.age.entry(mbid).or_insert(inherited);
	}

	fn commit(&mut self, now: u64, timestamp: u64) {
		self.days = now.saturating_sub(timestamp).div_euclid(SECOND_PER_DAY);
		self.removed.clear();
	}

	fn remove(&mut self, content: &str) {
		if let Some((rest, source)) = split_source(content) {
			self.removed.push(Removed { rest, source });
		}
	}

	fn replaced(&mut self, rest: &str) -> Option<Source> {
		let position = self.removed.iter().position(|each| each.rest == rest)?;

		Some(self.removed.remove(position).source)
	}
}

pub(super) fn parse_log(log: &str, now: u64) -> Age {
	let mut reading = Reading::default();

	for line in log.lines() {
		match Line::of(line) {
			Line::Added(content) => reading.add(content),
			Line::Commit(timestamp) => reading.commit(now, timestamp),
			Line::Other => {}
			Line::Removed(content) => reading.remove(content),
		}
	}

	reading.age
}

fn commit_timestamp(line: &str) -> Option<u64> {
	if line.is_empty() || !line.bytes().all(|byte| byte.is_ascii_digit()) {
		return None;
	}

	line.parse().ok()
}

pub(super) fn split_source(content: &str) -> Option<(String, Source)> {
	if content.trim_start().starts_with("//") {
		return None;
	}

	let (before, after) = content.split_once(SOURCE_PREFIX)?;
	let (mbid, tail) = after.split_once('"')?;

	Some((
		[before, SOURCE_PREFIX, "\"", tail].concat(),
		mbid.parse().ok()?,
	))
}
