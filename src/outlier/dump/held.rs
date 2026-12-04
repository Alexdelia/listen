use serde::{Deserialize, Serialize};

use listen_index::own::{self, Gap};

use super::super::{
	age,
	fetch::{Listen, ListenCount},
	gap,
};

#[derive(Deserialize, Serialize)]
pub(crate) struct Held {
	pub dump: String,
	#[serde(default)]
	pub reached: String,
	#[serde(default)]
	pub through: Option<u32>,
	#[serde(default)]
	pub gap: Vec<Gap>,
	pub covered: i64,
	pub count: ListenCount,
	#[serde(default)]
	pub fold: Option<ListenCount>,
}

pub(super) struct Carried {
	pub reached: String,
	pub through: Option<u32>,
	pub gap: Vec<Gap>,
	pub covered: i64,
	pub fold: ListenCount,
}

impl Held {
	pub(crate) fn ago(&self) -> miette::Result<u64> {
		age::days_since(&listen_clock::Wall, self.reached_at())
	}

	pub(super) fn recording(&self) -> usize {
		self.count.len()
			+ self
				.fold
				.iter()
				.flatten()
				.filter(|(mbid, _)| !self.count.contains_key(mbid))
				.count()
	}

	pub(crate) fn counted(&self) -> ListenCount {
		let mut count = self.count.clone();

		for (mbid, folded) in self.fold.iter().flatten() {
			let listen = count.entry(*mbid).or_insert_with(|| Listen {
				count: 0,
				track: folded.track.clone(),
				artist: folded.artist.clone(),
			});

			listen.count = listen.count.saturating_add(folded.count);
		}

		count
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

	pub(super) fn foldable(&self) -> bool {
		own::stamped(self.reach())
	}

	pub(super) fn apart(&self) -> bool {
		self.fold.is_some() || self.reach() == self.dump
	}

	pub(super) fn carried(self) -> Carried {
		Carried {
			reached: self.reach().to_string(),
			through: self.through,
			gap: self.gap,
			covered: self.covered,
			fold: self.fold.unwrap_or_default(),
		}
	}
}

impl Carried {
	pub(super) fn of(dump: &str) -> Self {
		Self {
			reached: dump.to_string(),
			through: None,
			gap: Vec::new(),
			covered: 0,
			fold: ListenCount::new(),
		}
	}
}
