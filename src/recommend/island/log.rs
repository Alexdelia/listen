use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{cache, declaration::Source};

const FILE: &str = "recommended.jsonl";

pub(super) fn path() -> miette::Result<PathBuf> {
	Ok(cache::root()?.join(FILE))
}

#[derive(Serialize, Deserialize)]
pub(super) struct Entry {
	pub mbid: Source,
	pub island: String,
	pub member: usize,
	pub score: f32,
	pub backer: u32,
	pub listener: u32,
	pub plays: u64,
	pub popularity_damp: f32,
	#[serde(default)]
	pub allow_known_artist: bool,
	pub granularity: f64,
	pub stay: bool,
	pub shown_at: DateTime<Utc>,
}
