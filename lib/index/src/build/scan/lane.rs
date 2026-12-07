use std::{
	iter,
	sync::{Condvar, Mutex, MutexGuard, PoisonError, TryLockError},
	thread,
};

use indicatif::ProgressBar;
use miette::IntoDiagnostic as _;

use crate::parallel;

pub(super) struct Lane {
	gate: Mutex<()>,
	ready: Condvar,
	slot: Vec<Mutex<duckdb::Connection>>,
}

struct Wake<'lane> {
	gate: &'lane Mutex<()>,
	ready: &'lane Condvar,
}

impl Lane {
	fn idle(&self) -> MutexGuard<'_, duckdb::Connection> {
		let mut gate = self.gate.lock().unwrap_or_else(PoisonError::into_inner);

		loop {
			if let Some(db) = self.slot.iter().find_map(unlocked) {
				return db;
			}

			gate = self
				.ready
				.wait(gate)
				.unwrap_or_else(PoisonError::into_inner);
		}
	}

	pub(super) fn of(db: duckdb::Connection, width: usize) -> miette::Result<Self> {
		iter::repeat_with(|| db.try_clone().map(Mutex::new))
			.take(width.saturating_sub(1))
			.collect::<Result<Vec<_>, _>>()
			.into_diagnostic()
			.map(|clone| Self {
				gate: Mutex::new(()),
				ready: Condvar::new(),
				slot: clone
					.into_iter()
					.chain(iter::once(Mutex::new(db)))
					.collect(),
			})
	}

	pub(super) fn spread<T>(
		&self,
		unit: &[T],
		bar: &ProgressBar,
		run: impl Fn(&duckdb::Connection, &T) -> miette::Result<()> + Sync,
	) -> miette::Result<()>
	where
		T: Sync,
	{
		thread::scope(|scope| {
			let running: Vec<_> = unit
				.iter()
				.map(|each| {
					scope.spawn(|| {
						let done = self.with(|db| run(db, each));
						bar.inc(1);

						done
					})
				})
				.collect();

			running
				.into_iter()
				.map(|joining| parallel::joined(joining.join()))
				.collect::<miette::Result<Vec<()>>>()
		})
		.map(drop)
	}

	pub(super) fn with<T>(&self, run: impl FnOnce(&duckdb::Connection) -> T) -> T {
		let _wake = Wake {
			gate: &self.gate,
			ready: &self.ready,
		};

		let db = self.idle();

		run(&db)
	}
}

impl Drop for Wake<'_> {
	fn drop(&mut self) {
		drop(self.gate.lock().unwrap_or_else(PoisonError::into_inner));
		self.ready.notify_one();
	}
}

fn unlocked(slot: &Mutex<duckdb::Connection>) -> Option<MutexGuard<'_, duckdb::Connection>> {
	match slot.try_lock() {
		Ok(db) => Some(db),
		Err(TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
		Err(TryLockError::WouldBlock) => None,
	}
}
