use miette::{IntoDiagnostic as _, WrapErr as _};
use serde::Deserialize;

use crate::declaration::Source;

#[derive(Deserialize)]
pub(super) struct Popularity {
	pub recording_mbid: Source,
	#[serde(default)]
	pub total_listen_count: Option<u64>,
	#[serde(default)]
	pub total_user_count: Option<u64>,
}

pub(super) fn popularity(body: &str) -> miette::Result<Vec<Popularity>> {
	serde_json::from_str(body)
		.into_diagnostic()
		.wrap_err("failed to parse recording popularity")
}
