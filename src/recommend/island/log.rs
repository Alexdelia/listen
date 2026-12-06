use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::{declaration::Source, recommend::rfc3339};

const FILE: &str = "recommended.jsonl";

#[derive(Serialize, Deserialize)]
pub(super) struct Entry {
	#[serde(default)]
	pub allow_known_artist: bool,
	pub backer: u32,
	pub granularity: f64,
	pub island: String,
	pub listener: u32,
	pub mbid: Source,
	pub member: usize,
	pub plays: u64,
	pub popularity_damp: f32,
	pub score: f32,
	#[serde(serialize_with = "rfc3339::serialize")]
	pub shown_at: Timestamp,
	pub stay: bool,
}

pub(super) fn path(root: &Path) -> PathBuf {
	root.join(FILE)
}
