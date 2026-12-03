use std::collections::VecDeque;

use chrono::Utc;
use console::Term;

use crate::prompt;

use super::super::{
	feed,
	log::Log,
	recommendation::{Origin, Recommendation},
	skip::Skip,
	turn,
};
use super::{
	log,
	score::{Candidate, Tuning},
};

pub(super) struct Island {
	pub name: String,
	pub member: usize,
}

pub(super) struct Stream {
	island: Vec<Island>,
	candidate: Vec<VecDeque<Candidate>>,
	turn: usize,
	served: usize,
	stay: bool,
	ask: bool,
	tuning: Tuning,
	granularity: f64,
	log: Log,
}

pub(super) fn stream(
	island: Vec<Island>,
	candidate: Vec<Vec<Candidate>>,
	ask: bool,
	tuning: Tuning,
	granularity: f64,
	log: Log,
) -> Stream {
	Stream {
		island,
		candidate: candidate.into_iter().map(VecDeque::from).collect(),
		turn: 0,
		served: 0,
		stay: true,
		ask,
		tuning,
		granularity,
		log,
	}
}

impl feed::Feed for Stream {
	fn next(&mut self, skip: &Skip) -> miette::Result<Option<Recommendation>> {
		self.forget(skip);

		if self.drained() {
			return Ok(None);
		}

		self.decide()?;

		let Some(candidate) = self
			.candidate
			.get_mut(self.turn)
			.and_then(VecDeque::pop_front)
		else {
			return Ok(None);
		};

		let island = self.island.get(self.turn);
		let name = island.map(|island| island.name.clone()).unwrap_or_default();
		let member = island.map_or(0, |island| island.member);

		self.log.append(&log::Entry {
			mbid: candidate.mbid,
			island: name.clone(),
			member,
			score: candidate.score,
			backer: candidate.backer,
			listener: candidate.listener,
			plays: candidate.plays,
			popularity_damp: self.tuning.damp,
			allow_known_artist: self.tuning.allow_known_artist,
			granularity: self.granularity,
			stay: self.stay,
			shown_at: Utc::now(),
		})?;

		let position = self.served;
		self.served += 1;

		Ok(Some(Recommendation {
			mbid: candidate.mbid,
			origin: Origin::Island {
				name,
				member,
				score: candidate.score,
				backer: candidate.backer,
				listener: candidate.listener,
				plays: candidate.plays,
				position,
				stay: self.stay,
			},
		}))
	}
}

impl Stream {
	fn forget(&mut self, skip: &Skip) {
		for candidate in &mut self.candidate {
			candidate.retain(|candidate| !skip.seen(candidate.mbid));
		}
	}

	fn decide(&mut self) -> miette::Result<()> {
		if self.served == 0 {
			self.turn = self.next_living(self.turn);
			self.stay = true;

			return Ok(());
		}

		if self.ask {
			self.stay = self.alive(self.turn) && self.asked()?;

			if !self.stay {
				self.turn = self.next_living(self.turn + 1);
			}

			return Ok(());
		}

		let previous = self.turn;
		self.turn = self.next_living(self.turn + 1);
		self.stay = self.turn == previous;

		Ok(())
	}

	fn asked(&self) -> miette::Result<bool> {
		let name = self
			.island
			.get(self.turn)
			.map(|island| island.name.as_str())
			.unwrap_or_default();

		prompt::confirm(&Term::stderr(), &format!("stay on {name}"), true)
	}

	fn next_living(&self, from: usize) -> usize {
		let count = self.candidate.len().max(1);

		turn::living(from, count, |turn| self.alive(turn)).unwrap_or(from % count)
	}

	fn alive(&self, turn: usize) -> bool {
		self.candidate
			.get(turn)
			.is_some_and(|candidate| !candidate.is_empty())
	}

	fn drained(&self) -> bool {
		self.candidate.iter().all(VecDeque::is_empty)
	}
}
