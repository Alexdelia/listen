use std::{io::Write, num::NonZeroUsize, path::Path, thread};

use console::style;
use miette::IntoDiagnostic as _;

use crate::{literal::literal, progress};

pub(super) const MIB: u64 = 1 << 20;
pub(super) const GIB: u64 = 1 << 30;

const MEMORY_PERCENT: u64 = 75;
pub(super) const LANE_MEMORY: u64 = 2 * GIB;
pub(super) const CHUNK: u64 = 4 * GIB;

pub(super) struct Size {
	pub batch: usize,
	pub lane: usize,
	pub memory: u64,
	pub thread: usize,
}

impl Size {
	pub(super) fn applied(&self, db: &duckdb::Connection, work: &Path) -> miette::Result<()> {
		db.execute_batch(&format!(
			"
set memory_limit='{memory}';
set threads={thread};
set temp_directory={spill};
set preserve_insertion_order=false;
",
			memory = self.limit(),
			thread = self.thread,
			spill = literal(&format!("{}/spill", work.display()))
		))
		.into_diagnostic()
	}

	pub(super) fn limit(&self) -> String {
		format!("{mib}MiB", mib = self.memory.div_euclid(MIB).max(1))
	}

	pub(super) fn of(offered: u64, dump: u64, shard: usize) -> Self {
		let thread = parallelism();
		let memory = offered.saturating_mul(MEMORY_PERCENT).div_euclid(100);

		Self {
			batch: batch(dump, shard),
			lane: lane(memory, thread),
			memory,
			thread,
		}
	}

	pub(super) fn tell(&self, err: &mut dyn Write) -> miette::Result<()> {
		progress::say(
			err,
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

fn parallelism() -> usize {
	thread::available_parallelism().map_or(1, NonZeroUsize::get)
}

pub(super) fn lane(memory: u64, thread: usize) -> usize {
	usize::try_from(memory.div_euclid(LANE_MEMORY))
		.unwrap_or(thread)
		.clamp(1, thread)
}

pub(super) fn batch(dump: u64, shard: usize) -> usize {
	usize::try_from(dump.div_ceil(CHUNK))
		.unwrap_or(shard)
		.clamp(1, shard.max(1))
}

pub(super) fn parse(said: &str) -> Option<u64> {
	let cut = said.find(|each: char| !each.is_ascii_digit() && each != '.')?;
	let (amount, unit) = said.split_at(cut);
	let factor = scale(unit.trim())?;

	let (whole, fraction) = amount.split_once('.').unwrap_or((amount, ""));
	let whole_part: u64 = whole.parse().ok()?;
	let tenth: u64 = match fraction.get(..1) {
		Some(first) => first.parse().ok()?,
		None => 0,
	};

	Some(
		whole_part
			.saturating_mul(factor)
			.saturating_add(tenth.saturating_mul(factor).div_euclid(10)),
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
