use chrono::NaiveDate;
use miette::{IntoDiagnostic as _, WrapErr as _};

use crate::recommend::recommendation::{Origin, Recommendation};

use super::jspf::Wrapper;

const RECORDING_PREFIX: &str = "https://musicbrainz.org/recording/";
const FIRST_POSITION: usize = 0;

pub(super) fn tracks(body: &str, week: NaiveDate) -> miette::Result<Vec<Recommendation>> {
	let playlist = serde_json::from_str::<Wrapper>(body)
		.into_diagnostic()
		.wrap_err("failed to parse playlist")?
		.playlist;

	Ok(playlist
		.track
		.into_iter()
		.zip(FIRST_POSITION..)
		.filter_map(|(track, position)| {
			Some(Recommendation {
				mbid: track
					.identifier
					.iter()
					.find_map(|identifier| identifier.strip_prefix(RECORDING_PREFIX))?
					.parse()
					.ok()?,
				origin: Origin::WeeklyExploration { week, position },
			})
		})
		.collect())
}
