use std::{collections::VecDeque, sync::Arc};

use chrono::{DateTime, Utc};
use console::Term;
use listen_clock::Clock;

use super::{
	super::{
		feed,
		log::Log,
		recommendation::{Origin, Recommendation},
		skip::Skip,
	},
	log,
	score::{Candidate, Tuning},
};

pub(super) struct Island {
	pub member: usize,
	pub name: String,
}

#[derive(Clone, Copy)]
pub(super) struct Setting {
	pub ask: bool,
	pub granularity: f64,
	pub tuning: Tuning,
}

pub(super) struct Stream {
	pub ask: bool,
	pub candidate: Vec<VecDeque<Candidate>>,
	pub clock: Arc<dyn Clock>,
	pub granularity: f64,
	pub island: Vec<Island>,
	pub log: Log,
	pub served: usize,
	pub stay: bool,
	pub term: Term,
	pub tuning: Tuning,
	pub turn: usize,
}

impl feed::Feed for Stream {
	fn next(&mut self, skip: &Skip) -> miette::Result<Option<Recommendation>> {
		self.forget(skip);

		if self.drained() {
			return Ok(None);
		}

		self.decide()?;

		self.candidate
			.get_mut(self.turn)
			.and_then(VecDeque::pop_front)
			.map_or(Ok(None), |candidate| serve(self, &candidate).map(Some))
	}
}

fn serve(stream: &mut Stream, candidate: &Candidate) -> miette::Result<Recommendation> {
	let (name, member) = stream.island.get(stream.turn).map_or_else(
		|| (String::new(), 0),
		|island| (island.name.clone(), island.member),
	);

	stream
		.log
		.append(&entry(stream, candidate, &name, member))?;

	let position = stream.served;
	stream.served = position.saturating_add(1);

	Ok(Recommendation {
		mbid: candidate.mbid,
		origin: Origin::Island {
			name,
			member,
			score: candidate.score,
			backer: candidate.backer,
			listener: candidate.listener,
			plays: candidate.plays,
			position,
			stay: stream.stay,
		},
	})
}

pub(super) fn stream(
	island: Vec<Island>,
	candidate: Vec<Vec<Candidate>>,
	setting: Setting,
	log: Log,
	clock: Arc<dyn Clock>,
	term: Term,
) -> Stream {
	Stream {
		ask: setting.ask,
		candidate: candidate.into_iter().map(VecDeque::from).collect(),
		clock,
		granularity: setting.granularity,
		island,
		log,
		served: 0,
		stay: true,
		term,
		tuning: setting.tuning,
		turn: 0,
	}
}

fn entry(stream: &Stream, candidate: &Candidate, name: &str, member: usize) -> log::Entry {
	log::Entry {
		allow_known_artist: stream.tuning.allow_known_artist,
		backer: candidate.backer,
		granularity: stream.granularity,
		island: name.to_owned(),
		listener: candidate.listener,
		mbid: candidate.mbid,
		member,
		plays: candidate.plays,
		popularity_damp: stream.tuning.damp,
		score: candidate.score,
		shown_at: DateTime::<Utc>::from(stream.clock.system()),
		stay: stream.stay,
	}
}
