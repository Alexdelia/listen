use miette::miette;
use musicbrainz_rs::entity::recording::Recording;

use super::duration;

pub(super) struct Measured<'measured> {
	pub length: i64,
	pub mbid: &'measured str,
	pub recording: &'measured Recording,
	pub title: String,
}

impl<'measured> Measured<'measured> {
	pub(super) fn of(
		recording: &'measured Recording,
		mbid: &'measured str,
	) -> miette::Result<Self> {
		let title = recording.title.trim().to_owned();
		if title.is_empty() {
			return Err(miette!("recording {mbid} has no title"));
		}

		let Some(length) = recording.length else {
			return Err(miette!(
				"recording {title} has no length, cannot confirm match by duration"
			));
		};

		Ok(Self {
			length: duration::round_sec(length),
			mbid,
			recording,
			title,
		})
	}
}
