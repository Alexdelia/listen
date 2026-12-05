use listen_clock::Clock;
use serde::{Deserialize, Serialize};

use listen_index::own::{self, Gap};

use super::super::{
	age,
	fetch::{Listen, ListenCount},
	gap,
};

#[derive(Deserialize, Serialize)]
pub(crate) struct Held {
	pub count: ListenCount,
	pub covered: i64,
	pub dump: String,
	#[serde(default)]
	pub fold: Option<ListenCount>,
	#[serde(default)]
	pub gap: Vec<Gap>,
	#[serde(default)]
	pub reached: String,
	#[serde(default)]
	pub through: Option<u32>,
}

pub(super) struct Carried {
	pub covered: i64,
	pub fold: ListenCount,
	pub gap: Vec<Gap>,
	pub reached: String,
	pub through: Option<u32>,
}

impl Held {
	pub(crate) fn ago(&self, clock: &dyn Clock) -> miette::Result<u64> {
		age::days_since(clock, self.reached_at())
	}

	pub(super) fn apart(&self) -> bool {
		self.fold.is_some() || self.reach() == self.dump
	}

	pub(super) fn carried(self) -> Carried {
		Carried {
			reached: self.reach().to_owned(),
			covered: self.covered,
			fold: self.fold.unwrap_or_default(),
			gap: self.gap,
			through: self.through,
		}
	}

	pub(crate) fn counted(&self) -> ListenCount {
		let mut count = self.count.clone();

		for (mbid, folded) in self.fold.iter().flatten() {
			let listen = count.entry(*mbid).or_insert_with(|| Listen {
				artist: folded.artist.clone(),
				count: 0,
				track: folded.track.clone(),
			});

			listen.count = listen.count.saturating_add(folded.count);
		}

		count
	}

	pub(super) fn foldable(&self) -> bool {
		own::stamped(self.reach())
	}

	pub(super) fn reach(&self) -> &str {
		if self.reached.is_empty() {
			return &self.dump;
		}

		&self.reached
	}

	pub(super) fn reached_at(&self) -> i64 {
		gap::seconds(self.reach()).unwrap_or(self.covered)
	}

	pub(super) fn recording(&self) -> usize {
		let folded_only = self
			.fold
			.iter()
			.flatten()
			.filter(|&(mbid, _)| !self.count.contains_key(mbid))
			.count();

		self.count.len().saturating_add(folded_only)
	}
}

impl Carried {
	pub(super) fn of(dump: &str) -> Self {
		Self {
			covered: 0,
			fold: ListenCount::new(),
			gap: Vec::new(),
			reached: dump.to_owned(),
			through: None,
		}
	}
}
