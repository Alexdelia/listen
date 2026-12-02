use std::fmt::Display;

use chrono::{DateTime, NaiveDate, Utc};
use console::style;
use serde::Serialize;

use crate::{
	declaration::{Q, Source},
	format::DATE_FORMAT,
};

use super::labelled::Labelled;

const COLLABORATIVE_FILTERING: &str = "collaborative-filtering";
const WEEKLY_EXPLORATION: &str = "weekly-exploration";
const LISTEN_BRAINZ: &str = "listenbrainz";
const ISLAND: &str = "island";
const FORECAST: &str = "forecast";

#[derive(Serialize)]
pub(super) struct Recommendation {
	pub mbid: Source,
	pub origin: Origin,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Origin {
	CollaborativeFiltering {
		position: usize,
		score: f32,
		latest_listened_at: Option<DateTime<Utc>>,
	},
	WeeklyExploration {
		week: NaiveDate,
		position: usize,
	},
	ListenCount {
		listen: u64,
		user: u64,
		released: Option<NaiveDate>,
		position: usize,
	},
	Island {
		name: String,
		member: usize,
		score: f32,
		backer: u32,
		listener: u32,
		plays: u64,
		position: usize,
		stay: bool,
	},
	Forecast {
		expected: f32,
		raw: f32,
		support: u32,
		near: Vec<Near>,
		position: usize,
		worth: f32,
		redundancy: f32,
	},
}

#[derive(Serialize)]
pub(super) struct Near {
	#[serde(flatten)]
	pub recording: Labelled,
	pub q: Q,
}

impl Origin {
	pub(super) fn source(&self) -> String {
		match self {
			Self::CollaborativeFiltering { .. } => text(COLLABORATIVE_FILTERING),
			Self::WeeklyExploration { week, .. } => {
				precise(WEEKLY_EXPLORATION, week.format(DATE_FORMAT))
			}
			Self::ListenCount { .. } => text(LISTEN_BRAINZ),
			Self::Island { name, .. } => precise(ISLAND, name),
			Self::Forecast { .. } => text(FORECAST),
		}
	}

	pub(super) const fn position(&self) -> usize {
		match self {
			Self::CollaborativeFiltering { position, .. }
			| Self::WeeklyExploration { position, .. }
			| Self::ListenCount { position, .. }
			| Self::Island { position, .. }
			| Self::Forecast { position, .. } => *position,
		}
	}

	pub(super) const fn latest_listened_at(&self) -> Option<DateTime<Utc>> {
		match self {
			Self::CollaborativeFiltering {
				latest_listened_at, ..
			} => *latest_listened_at,
			Self::WeeklyExploration { .. }
			| Self::ListenCount { .. }
			| Self::Island { .. }
			| Self::Forecast { .. } => None,
		}
	}
}

fn text(origin: &str) -> String {
	style(&origin).bold().white().to_string()
}

fn precise(origin: &str, precision: impl Display) -> String {
	format!(
		"{origin} {}",
		style(&precision).dim().white(),
		origin = text(origin)
	)
}
