use std::cmp::Reverse;

use jiff::{civil::Date, tz::Offset};
use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::declaration::Source;

use super::jspf::CreatedFor;

const PATCH: &str = "weekly-exploration";
const PLAYLIST_PREFIX: &str = "https://listenbrainz.org/playlist/";

pub(super) const CURRENT_WEEK: usize = 0;
pub(super) const LAST_WEEK: usize = 1;
const KEPT: usize = LAST_WEEK + 1;

pub(super) struct Exploration {
	pub mbid: Source,
	pub week: Date,
}

pub(super) fn explorations(body: &str) -> miette::Result<Vec<Exploration>> {
	let page = serde_json::from_str::<CreatedFor>(body)
		.into_diagnostic()
		.wrap_err("failed to parse created for playlists")?;

	let mut found = page
		.playlists
		.into_iter()
		.map(|wrapper| wrapper.playlist)
		.filter(|playlist| playlist.source_patch() == Some(PATCH))
		.filter_map(|playlist| {
			Some(Exploration {
				mbid: playlist
					.identifier
					.strip_prefix(PLAYLIST_PREFIX)?
					.parse()
					.ok()?,
				week: Offset::UTC.to_datetime(playlist.date).date(),
			})
		})
		.collect::<Vec<_>>();

	found.sort_unstable_by_key(|exploration| Reverse(exploration.week));
	found.truncate(KEPT);

	Ok(found)
}
