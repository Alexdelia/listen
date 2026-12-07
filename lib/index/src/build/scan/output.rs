use std::{io::Write, path::Path, sync::Mutex};

use crate::{board::Board, build::stage::Stage, dump::Shared, part, query};

use super::unit::Unit;

pub(super) struct Output<'scan> {
	keep: bool,
	writer: Mutex<&'scan mut (dyn Write + Send)>,
}

impl<'scan> Output<'scan> {
	pub(super) fn copied(&self, db: &duckdb::Connection, unit: &Unit) -> miette::Result<()> {
		if query::done(db, &unit.into) {
			return Ok(());
		}

		query::copy(db, &unit.into, &unit.select, self.keep, &mut self.shared())
	}

	pub(super) fn new(keep: bool, err: &'scan mut (dyn Write + Send)) -> Self {
		Self {
			keep,
			writer: Mutex::new(err),
		}
	}

	pub(super) fn shared(&self) -> Shared<'_, 'scan> {
		Shared::new(&self.writer)
	}

	pub(super) fn stepped(
		&self,
		db: &duckdb::Connection,
		board: &Board<'_, Stage>,
		stage: Stage,
		into: &Path,
		select: &str,
	) -> miette::Result<()> {
		part::step(
			db,
			board,
			stage,
			into,
			select,
			self.keep,
			&mut self.shared(),
		)
	}
}
