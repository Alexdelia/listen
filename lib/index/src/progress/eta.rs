use std::{
	fmt,
	time::{Duration, Instant},
};

use indicatif::{HumanDuration, ProgressState, style::ProgressTracker};

pub(super) const KEY: &str = "eta";

const NOTHING: &str = "-";

#[derive(Clone)]
pub(super) struct Eta {
	pub(super) start: Instant,
	pub(super) last: Instant,
	pub(super) done: u64,
}

impl Eta {
	pub(super) fn new() -> Self {
		let now = Instant::now();

		Self {
			start: now,
			last: now,
			done: 0,
		}
	}

	pub(super) fn left(&self, len: Option<u64>, pos: u64) -> Option<Duration> {
		let left = u128::from(len?.saturating_sub(pos));

		if left == 0 {
			return Some(Duration::ZERO);
		}

		if self.done == 0 {
			return None;
		}

		let took = self.last.saturating_duration_since(self.start).as_nanos();

		u64::try_from(took * left / u128::from(self.done))
			.ok()
			.map(Duration::from_nanos)
	}
}

impl ProgressTracker for Eta {
	fn clone_box(&self) -> Box<dyn ProgressTracker> {
		Box::new(self.clone())
	}

	fn tick(&mut self, state: &ProgressState, now: Instant) {
		if state.pos() == self.done {
			return;
		}

		self.done = state.pos();
		self.last = now;
	}

	fn reset(&mut self, _: &ProgressState, now: Instant) {
		self.start = now;
		self.last = now;
		self.done = 0;
	}

	fn write(&self, state: &ProgressState, w: &mut dyn fmt::Write) {
		let _ = match self.left(state.len(), state.pos()) {
			Some(left) => write!(w, "{:#}", HumanDuration(left)),
			None => write!(w, "{NOTHING}"),
		};
	}
}
