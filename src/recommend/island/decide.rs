use std::collections::VecDeque;

use crate::{prompt, recommend::skip::Skip};

use super::{super::turn, select::Stream};

impl Stream {
	fn alive(&self, turn: usize) -> bool {
		self.candidate
			.get(turn)
			.is_some_and(|served| !served.is_empty())
	}

	fn asked(&self) -> miette::Result<bool> {
		let name = self
			.island
			.get(self.turn)
			.map_or("", |island| island.name.as_str());

		prompt::confirm(&self.term, &format!("stay on {name}"), true)
	}

	pub(super) fn decide(&mut self) -> miette::Result<()> {
		if self.served == 0 {
			self.turn = self.next_living(self.turn);
			self.stay = true;

			return Ok(());
		}

		if self.ask {
			self.stay = self.alive(self.turn) && self.asked()?;

			if !self.stay {
				self.turn = self.next_living(self.turn.saturating_add(1));
			}

			return Ok(());
		}

		let previous = self.turn;
		self.turn = self.next_living(self.turn.saturating_add(1));
		self.stay = self.turn == previous;

		Ok(())
	}

	pub(super) fn drained(&self) -> bool {
		self.candidate.iter().all(VecDeque::is_empty)
	}

	pub(super) fn forget(&mut self, skip: &Skip) {
		for served in &mut self.candidate {
			served.retain(|candidate| !skip.seen(candidate.mbid));
		}
	}

	fn next_living(&self, from: usize) -> usize {
		let count = self.candidate.len().max(1);

		let fallback = from.rem_euclid(count);

		turn::living(from, count, |turn| self.alive(turn)).unwrap_or(fallback)
	}
}
