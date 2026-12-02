use chrono::{DateTime, Utc};
use miette::{IntoDiagnostic, WrapErr};
use serde::Deserialize;

use crate::{
	declaration::Source,
	recommend::recommendation::{Origin, Recommendation},
};

pub(super) struct Page {
	pub recommendation: Vec<Recommendation>,
	pub fetched: usize,
	pub total: usize,
}

pub(super) fn page(body: &str, offset: usize) -> miette::Result<Page> {
	let payload = serde_json::from_str::<Response>(body)
		.into_diagnostic()
		.wrap_err("failed to parse recommendation")?
		.payload;

	Ok(Page {
		recommendation: payload
			.mbids
			.into_iter()
			.zip(offset..)
			.map(|(entry, position)| Recommendation {
				mbid: entry.recording_mbid,
				origin: Origin::CollaborativeFiltering {
					position,
					score: entry.score,
					latest_listened_at: entry.latest_listened_at,
				},
			})
			.collect(),
		fetched: payload.count,
		total: payload.total_mbid_count,
	})
}

#[derive(Deserialize)]
struct Response {
	payload: Payload,
}

#[derive(Deserialize)]
struct Payload {
	count: usize,
	total_mbid_count: usize,
	mbids: Vec<RankedRecording>,
}

#[derive(Deserialize)]
struct RankedRecording {
	recording_mbid: Source,
	score: f32,
	latest_listened_at: Option<DateTime<Utc>>,
}
