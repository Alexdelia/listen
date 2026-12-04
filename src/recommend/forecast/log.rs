use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use listen_clock::Clock;
use serde::{Deserialize, Serialize};

use crate::declaration::Source;

use super::{
	diversify::{DIVERSITY, Pick},
	preference::ONE_PLAY,
};

const FILE: &str = "forecast.jsonl";

#[derive(Serialize, Deserialize)]
pub(super) struct Entry {
	pub allow_known_artist: bool,
	pub diversity: f32,
	pub expected: f32,
	pub mbid: Source,
	pub near: Vec<Source>,
	pub one_play: f32,
	pub raw: f32,
	pub shown_at: DateTime<Utc>,
	pub support: u32,
}

impl Entry {
	pub(super) fn of(pick: &Pick, allow_known_artist: bool, clock: &dyn Clock) -> Self {
		Self {
			allow_known_artist,
			diversity: DIVERSITY,
			expected: pick.expected,
			mbid: pick.mbid,
			near: pick.near.iter().map(|near| near.mbid).collect(),
			one_play: ONE_PLAY,
			raw: pick.raw,
			shown_at: DateTime::<Utc>::from(clock.system()),
			support: pick.support,
		}
	}
}

pub(super) fn path(root: &Path) -> PathBuf {
	root.join(FILE)
}
