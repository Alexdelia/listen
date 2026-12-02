use std::collections::VecDeque;

use super::{feed::Feed, recommendation::Recommendation, skip::Skip};

pub(super) struct Queue(VecDeque<Recommendation>);

impl Queue {
	pub(super) fn new(recommendation: Vec<Recommendation>) -> Self {
		Self(recommendation.into())
	}
}

impl Feed for Queue {
	fn next(&mut self, _skip: &Skip) -> miette::Result<Option<Recommendation>> {
		Ok(self.0.pop_front())
	}
}
