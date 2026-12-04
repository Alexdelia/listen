use chrono::{DateTime, Utc};
use miette::{IntoDiagnostic as _, WrapErr as _};
use serde::Deserialize;

use crate::{
	declaration::Source,
	recommend::recommendation::{Origin, Recommendation},
};

pub(super) struct Page {
	pub fetched: usize,
	pub recommendation: Vec<Recommendation>,
	pub total: usize,
}

#[derive(Deserialize)]
struct Response {
	payload: Payload,
}

#[derive(Deserialize)]
struct Payload {
	count: usize,
	mbids: Vec<RankedRecording>,
	total_mbid_count: usize,
}

#[derive(Deserialize)]
struct RankedRecording {
	latest_listened_at: Option<DateTime<Utc>>,
	recording_mbid: Source,
	score: f32,
}

pub(super) fn page(body: &str, offset: usize) -> miette::Result<Page> {
	let payload = serde_json::from_str::<Response>(body)
		.into_diagnostic()
		.wrap_err("failed to parse recommendation")?
		.payload;

	Ok(Page {
		fetched: payload.count,
		recommendation: payload
			.mbids
			.into_iter()
			.zip(offset..)
			.map(|(entry, position)| Recommendation {
				mbid: entry.recording_mbid,
				origin: Origin::CollaborativeFiltering {
					latest_listened_at: entry.latest_listened_at,
					position,
					score: entry.score,
				},
			})
			.collect(),
		total: payload.total_mbid_count,
	})
}
