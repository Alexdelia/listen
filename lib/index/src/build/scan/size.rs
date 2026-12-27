use std::{io::Write, num::NonZeroUsize, path::Path, thread};

use console::style;
use miette::IntoDiagnostic as _;

use crate::{
	literal::literal,
	memory::{self, GIB},
	progress,
};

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
		memory::limit(self.memory)
	}

	pub(super) fn of(offered: u64, dump: u64, shard: usize) -> Self {
		let thread = parallelism();
		let memory = memory::share(offered);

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
