use std::{
	ops::Deref,
	sync::{Condvar, Mutex, MutexGuard, PoisonError},
	thread,
};

use indicatif::ProgressBar;
use miette::IntoDiagnostic;

use super::super::super::parallel;

pub(super) struct Lane {
	free: Mutex<Vec<duckdb::Connection>>,
	ready: Condvar,
}

pub(crate) struct Held<'a> {
	lane: &'a Lane,
	db: Option<duckdb::Connection>,
}

impl Lane {
	pub(super) fn of(db: duckdb::Connection, width: usize) -> miette::Result<Self> {
		let mut free = Vec::with_capacity(width.max(1));
		for _ in 1..width {
			free.push(db.try_clone().into_diagnostic()?);
		}
		free.push(db);

		Ok(Self {
			free: Mutex::new(free),
			ready: Condvar::new(),
		})
	}

	pub(super) fn take(&self) -> Held<'_> {
		let mut free = self.pool();

		loop {
			if let Some(db) = free.pop() {
				return Held {
					lane: self,
					db: Some(db),
				};
			}

			free = self
				.ready
				.wait(free)
				.unwrap_or_else(PoisonError::into_inner);
		}
	}

	pub(super) fn spread<T: Sync>(
		&self,
		unit: &[T],
		bar: &ProgressBar,
		run: impl Fn(&duckdb::Connection, &T) -> miette::Result<()> + Sync,
	) -> miette::Result<()> {
		thread::scope(|scope| {
			let running: Vec<_> = unit
				.iter()
				.map(|unit| {
					scope.spawn(|| {
						let done = run(&self.take(), unit);
						bar.inc(1);

						done
					})
				})
				.collect();

			running
				.into_iter()
				.map(|running| parallel::joined(running.join()))
				.collect::<miette::Result<Vec<()>>>()
		})?;

		Ok(())
	}

	pub(super) fn pool(&self) -> MutexGuard<'_, Vec<duckdb::Connection>> {
		self.free.lock().unwrap_or_else(PoisonError::into_inner)
	}
}

impl Deref for Held<'_> {
	type Target = duckdb::Connection;

	fn deref(&self) -> &Self::Target {
		self.db.as_ref().unwrap_or_else(|| unreachable!())
	}
}

impl Drop for Held<'_> {
	fn drop(&mut self) {
		if let Some(db) = self.db.take() {
			self.lane.pool().push(db);
			self.lane.ready.notify_one();
		}
	}
}
