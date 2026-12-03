use std::num::NonZeroUsize;

use console::style;
use listen_terminal::Complaint;

use super::super::super::progress;

pub(super) const MIB: u64 = 1 << 20;
pub(super) const GIB: u64 = 1 << 30;

const MEMORY_PERCENT: u64 = 75;
pub(super) const LANE_MEMORY: u64 = 2 * GIB;
pub(super) const CHUNK: u64 = 4 * GIB;

pub(super) struct Size {
	pub thread: usize,
	pub lane: usize,
	pub batch: usize,
	pub(super) memory: u64,
}

impl Size {
	pub(super) fn of(offered: u64, dump: u64, shard: usize) -> Self {
		let thread = thread();
		let memory = offered * MEMORY_PERCENT / 100;

		Self {
			thread,
			lane: lane(memory, thread),
			batch: batch(dump, shard),
			memory,
		}
	}

	pub(super) fn limit(&self) -> String {
		format!("{mib}MiB", mib = (self.memory / MIB).max(1))
	}

	pub(super) fn tell(&self) -> miette::Result<()> {
		progress::say(
			&mut Complaint,
			format!(
				"{}{}{}{}{}{}{}{}",
				style(self.thread).dim().bold(),
				style(" thread, ").dim(),
				style(progress::bytes(self.memory)).dim().bold(),
				style(
					" memory, \
			"
				)
				.dim(),
				style(self.lane).dim().bold(),
				style(" query at once, dump read in ").dim(),
				style(self.batch).dim().bold(),
				style(" slice").dim()
			),
		)
	}
}

pub(super) fn offered(db: &duckdb::Connection) -> u64 {
	let said: String = db
		.query_row("select current_setting('memory_limit')", [], |row| {
			row.get(0)
		})
		.unwrap_or_default();

	parse(&said).unwrap_or(LANE_MEMORY)
}

fn thread() -> usize {
	std::thread::available_parallelism().map_or(1, NonZeroUsize::get)
}

pub(super) fn lane(memory: u64, thread: usize) -> usize {
	usize::try_from(memory / LANE_MEMORY)
		.unwrap_or(thread)
		.clamp(1, thread)
}

pub(super) fn batch(dump: u64, shard: usize) -> usize {
	usize::try_from(dump.div_ceil(CHUNK))
		.unwrap_or(shard)
		.clamp(1, shard.max(1))
}

pub(super) fn parse(said: &str) -> Option<u64> {
	let cut = said.find(|c: char| !c.is_ascii_digit() && c != '.')?;
	let (amount, unit) = said.split_at(cut);
	let scale = scale(unit.trim())?;

	let (whole, fraction) = amount.split_once('.').unwrap_or((amount, ""));
	let whole: u64 = whole.parse().ok()?;
	let tenth: u64 = match fraction.get(..1) {
		Some(tenth) => tenth.parse().ok()?,
		None => 0,
	};

	Some(
		whole
			.saturating_mul(scale)
			.saturating_add(tenth * scale / 10),
	)
}

fn scale(unit: &str) -> Option<u64> {
	match unit {
		"B" | "bytes" => Some(1),
		"KiB" => Some(1 << 10),
		"MiB" => Some(MIB),
		"GiB" => Some(GIB),
		"TiB" => Some(1 << 40),
		_ => None,
	}
}
