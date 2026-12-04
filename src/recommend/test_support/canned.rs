use std::collections::VecDeque;

use crate::recommend::{feed::Feed, recommendation::Recommendation, skip::Skip};

struct Canned(VecDeque<Recommendation>);

impl Feed for Canned {
	fn next(&mut self, _skip: &Skip) -> miette::Result<Option<Recommendation>> {
		Ok(self.0.pop_front())
	}
}

pub(in crate::recommend) fn canned(recommendation: Vec<Recommendation>) -> Box<dyn Feed> {
	Box::new(Canned(recommendation.into()))
}
