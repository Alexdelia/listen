use std::ops::Deref;

use indicatif::ProgressBar;
use listen_clock::Clock;
use miette::miette;

use super::progress::{self, Measure};

pub(super) const ONCE: u64 = 1;

pub(super) trait Planned: Copy + Eq {
	type Cost;

	fn measure(self, cost: &Self::Cost) -> Measure;

	fn title(self) -> &'static str;
}

pub(super) struct Chain {
	pub byte: u64,
	pub dump: u64,
}

pub(super) struct Board<'clock, S> {
	clock: &'clock dyn Clock,
	shown: Vec<Shown<S>>,
}

pub(crate) struct Running {
	bar: ProgressBar,
}

struct Shown<S> {
	bar: ProgressBar,
	measure: Measure,
	stage: S,
}

impl<'clock, S: Planned> Board<'clock, S> {
	pub(super) fn of(clock: &'clock dyn Clock, plan: &[S], cost: &S::Cost) -> miette::Result<Self> {
		let mut shown = Vec::with_capacity(plan.len());

		for stage in plan {
			let measure = stage.measure(cost);

			shown.push(Shown {
				bar: progress::waiting_bar(measure, stage.title())?,
				measure,
				stage: *stage,
			});
		}

		Ok(Self { clock, shown })
	}

	pub(super) fn run<T>(
		&self,
		stage: S,
		work: impl FnOnce(&Running) -> miette::Result<T>,
	) -> miette::Result<T> {
		let bar = self.start(stage)?;

		work(&bar)
	}

	pub(super) fn start(&self, stage: S) -> miette::Result<Running> {
		let shown = self
			.shown
			.iter()
			.find(|shown| shown.stage == stage)
			.ok_or_else(|| miette!("no bar was planned for {title}", title = stage.title()))?;

		progress::started(self.clock, &shown.bar, stage.title(), shown.measure)?;

		Ok(Running {
			bar: shown.bar.clone(),
		})
	}
}

impl<S> Drop for Board<'_, S> {
	fn drop(&mut self) {
		for shown in &self.shown {
			progress::ended(&shown.bar);
		}
	}
}

impl Deref for Running {
	type Target = ProgressBar;

	fn deref(&self) -> &Self::Target {
		&self.bar
	}
}

impl Drop for Running {
	fn drop(&mut self) {
		progress::ended(&self.bar);
	}
}
