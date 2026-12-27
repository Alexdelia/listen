use std::{
	io::Write,
	path::{Path, PathBuf},
};

use listen_clock::Clock;
use miette::IntoDiagnostic as _;

use crate::{
	board::{Board, Running},
	build::stage::{self, Stage},
	dump::Shared,
	memory, query, shard,
};

use super::{
	lane::Lane,
	output::Output,
	size::Size,
	unit::{self, Unit},
};

pub(in crate::build) struct Scan<'scan> {
	batch: usize,
	board: Board<'scan, Stage>,
	lane: Lane,
	output: Output<'scan>,
	shard: Vec<String>,
	work: PathBuf,
}

impl<'scan> Scan<'scan> {
	pub(in crate::build) fn batched(
		&self,
		stage: Stage,
		part: &str,
		query: &dyn Fn(&str) -> String,
	) -> miette::Result<PathBuf> {
		let partial = self.work.join(part);
		unit::created(&partial)?;

		self.produce(
			stage,
			&unit::sliced(&partial, &self.shard, self.batch, query),
		)
		.map(|()| partial)
	}

	pub(in crate::build) fn bucketed(
		&self,
		into: &Path,
		stage: Stage,
		query: &dyn Fn(u32) -> String,
	) -> miette::Result<()> {
		unit::created(into)?;

		self.produce(stage, &unit::bucketed(into, query))
	}

	pub(in crate::build) fn count(&self, of: &Path) -> miette::Result<u64> {
		self.with(|db| query::count(db, of))
	}

	pub(in crate::build) fn of(
		work: &Path,
		dump: &Path,
		clock: &'scan dyn Clock,
		keep: bool,
		err: &'scan mut (dyn Write + Send),
	) -> miette::Result<Self> {
		let shard = shard::of(dump)?;

		duckdb::Connection::open_in_memory()
			.into_diagnostic()
			.map_or_else(Err, |db| Self::sized(db, work, shard, clock, keep, err))
	}

	fn produce(&self, stage: Stage, unit: &[Unit]) -> miette::Result<()> {
		self.stage(stage).map_or_else(Err, |bar| {
			bar.set_length(u64::try_from(unit.len()).unwrap_or_default());

			self.lane
				.spread(unit, &bar, |db, each| self.output.copied(db, each))
		})
	}

	pub(in crate::build) fn shared(&self) -> Shared<'_, 'scan> {
		self.output.shared()
	}

	fn sized(
		db: duckdb::Connection,
		work: &Path,
		shard: shard::Shard,
		clock: &'scan dyn Clock,
		keep: bool,
		err: &'scan mut (dyn Write + Send),
	) -> miette::Result<Self> {
		let size = Size::of(memory::offered(&db), shard.bytes, shard.path.len());

		size.applied(&db, work)?;

		size.tell(&mut *err)?;

		Lane::of(db, size.lane).map_or_else(Err, |lane| {
			Board::of(clock, &stage::PLAN, &size.batch).map(|board| Self {
				batch: size.batch,
				board,
				lane,
				output: Output::new(keep, err),
				shard: shard.path,
				work: work.to_path_buf(),
			})
		})
	}

	pub(in crate::build) fn stage(&self, stage: Stage) -> miette::Result<Running> {
		self.board.start(stage)
	}

	pub(in crate::build) fn step(
		&self,
		stage: Stage,
		into: &Path,
		select: &str,
	) -> miette::Result<()> {
		self.with(|db| self.output.stepped(db, &self.board, stage, into, select))
	}

	pub(in crate::build) fn with<T>(&self, run: impl FnOnce(&duckdb::Connection) -> T) -> T {
		self.lane.with(run)
	}

	pub(in crate::build) fn work(&self) -> &Path {
		&self.work
	}
}
