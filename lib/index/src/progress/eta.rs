use std::{
	fmt,
	time::{Duration, Instant},
};

use indicatif::{HumanDuration, ProgressState, style::ProgressTracker};

pub(super) const KEY: &str = "eta";

const NOTHING: &str = "-";

#[derive(Clone)]
pub(super) struct Eta {
	pub done: u64,
	pub last: Instant,
	pub start: Instant,
}

impl Eta {
	pub(super) fn left(&self, len: Option<u64>, pos: u64) -> Option<Duration> {
		let left = u128::from(len?.saturating_sub(pos));

		if left == 0 {
			return Some(Duration::ZERO);
		}

		if self.done == 0 {
			return None;
		}

		let took = self.last.saturating_duration_since(self.start).as_nanos();
		let projected = took
			.checked_mul(left)
			.and_then(|total| total.checked_div(u128::from(self.done)))?;

		u64::try_from(projected).ok().map(Duration::from_nanos)
	}

	pub(super) const fn new(start: Instant) -> Self {
		Self {
			done: 0,
			last: start,
			start,
		}
	}
}

impl ProgressTracker for Eta {
	fn clone_box(&self) -> Box<dyn ProgressTracker> {
		Box::new(self.clone())
	}

	fn reset(&mut self, _: &ProgressState, now: Instant) {
		self.start = now;
		self.last = now;
		self.done = 0;
	}

	fn tick(&mut self, state: &ProgressState, now: Instant) {
		if state.pos() == self.done {
			return;
		}

		self.done = state.pos();
		self.last = now;
	}

	fn write(&self, state: &ProgressState, w: &mut dyn fmt::Write) {
		match self.left(state.len(), state.pos()) {
			Some(left) => write!(w, "{:#}", HumanDuration(left)),
			None => w.write_str(NOTHING),
		}
		.unwrap_or_default();
	}
}
