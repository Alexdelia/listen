use std::fmt::Display;

use chrono::{DateTime, Utc};
use console::style;

use crate::format::DATE_FORMAT;

use super::Origin;

const COLLABORATIVE_FILTERING: &str = "collaborative-filtering";
const FORECAST: &str = "forecast";
const ISLAND: &str = "island";
const LISTEN_BRAINZ: &str = "listenbrainz";
const WEEKLY_EXPLORATION: &str = "weekly-exploration";

pub(super) struct Fact {
	pub latest_listened_at: Option<DateTime<Utc>>,
	pub position: usize,
	pub source: String,
}

impl Fact {
	const fn unlistened(position: usize, source: String) -> Self {
		Self {
			latest_listened_at: None,
			position,
			source,
		}
	}
}

impl Origin {
	pub(super) fn into_fact(self) -> Fact {
		match self {
			Self::CollaborativeFiltering {
				latest_listened_at,
				position,
				score: _score,
			} => Fact {
				latest_listened_at,
				position,
				source: text(COLLABORATIVE_FILTERING),
			},
			Self::Forecast {
				expected: _expected,
				near: _near,
				position,
				raw: _raw,
				redundancy: _redundancy,
				support: _support,
				worth: _worth,
			} => Fact::unlistened(position, text(FORECAST)),
			Self::Island {
				backer: _backer,
				listener: _listener,
				member: _member,
				name,
				plays: _plays,
				position,
				score: _score,
				stay: _stay,
			} => Fact::unlistened(position, precise(ISLAND, name)),
			Self::ListenCount {
				listen: _listen,
				position,
				released: _released,
				user: _user,
			} => Fact::unlistened(position, text(LISTEN_BRAINZ)),
			Self::WeeklyExploration { position, week } => Fact::unlistened(
				position,
				precise(WEEKLY_EXPLORATION, week.format(DATE_FORMAT)),
			),
		}
	}

	pub(in crate::recommend) fn latest_listened_at(&self) -> Option<DateTime<Utc>> {
		self.clone().into_fact().latest_listened_at
	}

	pub(in crate::recommend) fn position(&self) -> usize {
		self.clone().into_fact().position
	}

	pub(in crate::recommend) fn source(&self) -> String {
		self.clone().into_fact().source
	}
}

fn precise(origin: &str, precision: impl Display) -> String {
	format!(
		"{origin} {}",
		style(&precision).dim().white(),
		origin = text(origin)
	)
}

fn text(origin: &str) -> String {
	style(&origin).bold().white().to_string()
}
