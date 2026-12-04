use std::{collections::HashMap, io::Write};

use console::style;
use miette::{IntoDiagnostic as _, miette};
use serde::{Deserialize, Serialize};

use crate::{declaration::Source, endpoint::Remote, listen_brainz};

const RANGE: &str = "all_time";
const PAGE: usize = 1000;

pub(super) type ListenCount = HashMap<Source, Listen>;

#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Listen {
	pub artist: String,
	pub count: u32,
	pub track: String,
}

#[derive(Deserialize)]
struct Payload {
	count: usize,
	recordings: Vec<StatRecording>,
	total_recording_count: usize,
}

#[derive(Deserialize)]
struct Response {
	payload: Payload,
}

#[derive(Deserialize)]
struct StatRecording {
	#[serde(default)]
	artist_name: String,
	listen_count: u32,
	recording_mbid: Option<Source>,
	#[serde(default)]
	track_name: String,
}

pub(super) fn listen_count(
	remote: &Remote<'_>,
	err: &mut dyn Write,
	username: &str,
) -> miette::Result<ListenCount> {
	let mut count = ListenCount::new();
	let mut fetched = 0_usize;

	let total = loop {
		let payload = page(remote, username, fetched)?;

		count.extend(payload.recordings.into_iter().filter_map(listen_of));

		fetched = fetched.saturating_add(payload.count);
		if payload.count == 0 || fetched >= payload.total_recording_count {
			break payload.total_recording_count;
		}
	};

	if total > fetched {
		writeln!(
			err,
			"{}\n",
			style(format!(
				"listenbrainz caps at top {fetched}/{total} recording: the tail shows 0 listen"
			))
			.yellow()
		)
		.into_diagnostic()?;
	}

	Ok(count)
}

fn listen_of(recording: StatRecording) -> Option<(Source, Listen)> {
	recording.recording_mbid.map(|mbid| {
		(
			mbid,
			Listen {
				artist: recording.artist_name,
				count: recording.listen_count,
				track: recording.track_name,
			},
		)
	})
}

fn page(remote: &Remote<'_>, username: &str, offset: usize) -> miette::Result<Payload> {
	let body = listen_brainz::get(
		remote,
		&format!("stats/user/{username}/recordings?range={RANGE}&count={PAGE}&offset={offset}"),
		&format!("failed to fetch listen stats for {username}"),
	)?
	.body;

	if body.trim().is_empty() {
		return Err(miette!(
			help = "stats are computed periodically, the user may have no listens yet",
			"listenbrainz has no computed listen stats for {username}"
		));
	}

	let response: Response = serde_json::from_str(&body)
		.map_err(|error| miette!("failed to parse listen stats for {username}\n{error}"))?;

	Ok(response.payload)
}
