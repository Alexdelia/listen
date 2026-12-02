use chrono::{DateTime, NaiveDateTime};

use console::style;
use listen_index::own::Gap;

use super::age;

const OFFSET: &str = "%Y-%m-%d %H:%M:%S%.f%:z";
const NAIVE: &str = "%Y-%m-%d %H:%M:%S%.f";

pub(super) struct Window {
	pub from: u64,
	pub to: u64,
}

pub(super) struct Covered {
	pub ago: u64,
	pub gap: Vec<Window>,
}

impl Covered {
	pub(super) fn days(&self, age: u64) -> u64 {
		age.saturating_sub(self.ago)
			.saturating_sub(self.missed(age))
	}

	fn missed(&self, age: u64) -> u64 {
		self.gap
			.iter()
			.map(|window| self.overlap(window, age))
			.sum()
	}

	fn overlap(&self, window: &Window, age: u64) -> u64 {
		window.from.min(age).saturating_sub(window.to.max(self.ago))
	}
}

impl Window {
	pub(super) const fn days(&self) -> u64 {
		self.from.saturating_sub(self.to)
	}
}

pub(super) fn covered(ago: u64, gap: &[Gap]) -> miette::Result<Covered> {
	let mut window = Vec::with_capacity(gap.len());
	let mut held = Vec::with_capacity(gap.len());

	for gap in gap {
		match read(gap)? {
			Some(read) => {
				held.push((gap, read.days()));
				window.push(read);
			}
			None => unreadable(gap),
		}
	}

	holed(&held);

	Ok(Covered { ago, gap: window })
}

fn holed(held: &[(&Gap, u64)]) {
	if held.is_empty() {
		return;
	}

	println!(
		"{}{}{}{}",
		style(&held.len()).bold().yellow(),
		style(" window no dump covered, ").yellow(),
		style(&held.iter().map(|(_, day)| day).sum::<u64>())
			.bold()
			.yellow(),
		style(" day of listens out of the counts").yellow()
	);

	for (gap, day) in held {
		println!(
			"{} {} {}",
			style(&gap.from).dim(),
			style("to").yellow(),
			style(format!("{to} ({day} day)", to = gap.to)).dim()
		);
	}
}

fn read(gap: &Gap) -> miette::Result<Option<Window>> {
	let Some((from, to)) = seconds(&gap.from).zip(seconds(&gap.to)) else {
		return Ok(None);
	};

	Ok(Some(Window {
		from: age::days_since(from)?,
		to: age::days_since(to)?,
	}))
}

pub(super) fn seconds(stamp: &str) -> Option<i64> {
	DateTime::parse_from_str(stamp, OFFSET)
		.map(|at| at.timestamp())
		.ok()
		.or_else(|| {
			NaiveDateTime::parse_from_str(stamp, NAIVE)
				.map(|at| at.and_utc().timestamp())
				.ok()
		})
}

fn unreadable(gap: &Gap) {
	eprintln!(
		"{}{}{}{}{}",
		style("cannot read the window ").yellow(),
		style(&gap.from).bold().yellow(),
		style(" to ").yellow(),
		style(&gap.to).bold().yellow(),
		style(
			", \
		the days it holds are counted as covered"
		)
		.yellow()
	);
}
