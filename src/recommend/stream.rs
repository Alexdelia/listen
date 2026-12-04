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
	pub recommendation: Recommendation,
	pub turn: usize,
}

#[derive(Serialize)]
pub(super) struct Skipped {
	pub index: usize,
	pub mbid: Source,
	pub reason: Reason,
	pub turn: usize,
}

pub(super) struct Stream {
	feed: Vec<Option<Box<dyn Feed>>>,
	read: usize,
	skipped: Vec<Skipped>,
	turn: usize,
	unlistened: bool,
}

impl Stream {
	fn living(&self) -> Option<usize> {
		turn::living(self.turn, self.feed.len(), |turn| {
			self.feed.get(turn).is_some_and(Option::is_some)
		})
	}

	pub(super) fn new(feed: Vec<Box<dyn Feed>>, unlistened: bool) -> Self {
		Self {
			feed: feed.into_iter().map(Some).collect(),
			read: 0,
			skipped: Vec::new(),
			turn: 0,
			unlistened,
		}
	}

	pub(super) fn next(&mut self, skip: &mut Skip) -> miette::Result<Option<Shown>> {
		while let Some(turn) = self.living() {
			let Some(recommendation) = self.pull(turn, skip)? else {
				self.retire(turn);
				continue;
			};

			let index = self.read;
			self.read = index.saturating_add(1);
			self.turn = turn.saturating_add(1);
			let mbid = recommendation.mbid;

			let listened = self.unlistened && recommendation.origin.latest_listened_at().is_some();
			if let Some(reason) = listened
				.then_some(Reason::Listened)
				.or_else(|| skip.admit(mbid))
			{
				self.skipped.push(Skipped {
					index,
					mbid,
					reason,
					turn,
				});
				continue;
			}

			return Ok(Some(Shown {
				index,
				recommendation,
				turn,
			}));
		}

		Ok(None)
	}

	fn pull(&mut self, turn: usize, skip: &Skip) -> miette::Result<Option<Recommendation>> {
		self.feed
			.get_mut(turn)
			.and_then(Option::as_mut)
			.map_or(Ok(None), |feed| feed.next(skip))
	}

	fn retire(&mut self, turn: usize) {
		self.feed
			.get_mut(turn)
			.into_iter()
			.for_each(|feed| *feed = None);
	}

	pub(super) fn skipped(&self) -> &[Skipped] {
		&self.skipped
	}
}
