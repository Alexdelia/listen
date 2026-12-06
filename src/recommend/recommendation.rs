mod fact;
mod label;

use jiff::{Timestamp, civil::Date};
use serde::Serialize;

use crate::declaration::{Quality, Source};

use super::{labelled::Labelled, rfc3339};

#[derive(Serialize)]
pub(super) struct Recommendation {
	pub mbid: Source,
	pub origin: Origin,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Origin {
	CollaborativeFiltering {
		#[serde(serialize_with = "rfc3339::serialize_option")]
		latest_listened_at: Option<Timestamp>,
		position: usize,
		score: f32,
	},
	Forecast {
		expected: f32,
		near: Vec<Near>,
		position: usize,
		raw: f32,
		redundancy: f32,
		support: u32,
		worth: f32,
	},
	Island {
		backer: u32,
		listener: u32,
		member: usize,
		name: String,
		plays: u64,
		position: usize,
		score: f32,
		stay: bool,
	},
	ListenCount {
		listen: u64,
		position: usize,
		released: Option<Date>,
		user: u64,
	},
	WeeklyExploration {
		position: usize,
		week: Date,
	},
}

#[derive(Clone, Serialize)]
pub(super) struct Near {
	#[serde(rename = "q")]
	pub quality: Quality,
	#[serde(flatten)]
	pub recording: Labelled,
}
