use serde::Serialize;

use crate::declaration::Source;

use super::{
	feed::Feed,
	recommendation::Recommendation,
	skip::{Reason, Skip},
	turn,
};

pub(super) struct Shown {
	pub index: usize,
	pub turn: usize,
	pub recommendation: Recommendation,
}

#[derive(Serialize)]
pub(super) struct Skipped {
	pub index: usize,
	pub turn: usize,
	pub mbid: Source,
	pub reason: Reason,
}

pub(super) struct Stream {
	feed: Vec<Option<Box<dyn Feed>>>,
	turn: usize,
	unlistened: bool,
	read: usize,
	skipped: Vec<Skipped>,
}

impl Stream {
	pub(super) fn new(feed: Vec<Box<dyn Feed>>, unlistened: bool) -> Self {
		Self {
			feed: feed.into_iter().map(Some).collect(),
			turn: 0,
			unlistened,
			read: 0,
			skipped: Vec::new(),
		}
	}

	pub(super) fn skipped(&self) -> &[Skipped] {
		&self.skipped
	}

	pub(super) fn next(&mut self, skip: &mut Skip) -> miette::Result<Option<Shown>> {
		while let Some(turn) = self.living() {
			let Some(recommendation) = self.pull(turn, skip)? else {
				self.retire(turn);
				continue;
			};

			let index = self.read;
			self.read += 1;
			self.turn = turn + 1;
			let mbid = recommendation.mbid;

			let listened = self.unlistened && recommendation.origin.latest_listened_at().is_some();
			if let Some(reason) = listened
				.then_some(Reason::Listened)
				.or_else(|| skip.stale(mbid))
			{
				self.skipped.push(Skipped {
					index,
					turn,
					mbid,
					reason,
				});
				continue;
			}

			skip.fresh(mbid);

			return Ok(Some(Shown {
				index,
				turn,
				recommendation,
			}));
		}

		Ok(None)
	}

	fn pull(&mut self, turn: usize, skip: &Skip) -> miette::Result<Option<Recommendation>> {
		match self.feed.get_mut(turn) {
			Some(Some(feed)) => feed.next(skip),
			_ => Ok(None),
		}
	}

	fn retire(&mut self, turn: usize) {
		if let Some(feed) = self.feed.get_mut(turn) {
			*feed = None;
		}
	}

	fn living(&self) -> Option<usize> {
		turn::living(self.turn, self.feed.len(), |turn| {
			self.feed.get(turn).is_some_and(Option::is_some)
		})
	}
}
