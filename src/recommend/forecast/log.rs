use std::path::{Path, PathBuf};

use jiff::Timestamp;
use listen_clock::{Clock, timestamp};
use serde::{Deserialize, Serialize};

use crate::{declaration::Source, recommend::rfc3339};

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
	#[serde(serialize_with = "rfc3339::serialize")]
	pub shown_at: Timestamp,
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
			shown_at: timestamp(clock),
			support: pick.support,
		}
	}
}

pub(super) fn path(root: &Path) -> PathBuf {
	root.join(FILE)
}
