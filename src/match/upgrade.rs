use std::path::Path;

use musicbrainz_rs::entity::recording::Recording;

use super::{find, lookup::Lookup, outcome::Outcome, record};

pub(super) async fn run(
	lookup: &Lookup<'_>,
	recording: &Recording,
	title: &str,
	length: i64,
	path: &Path,
	mbid: &str,
	recommend: bool,
) -> miette::Result<Outcome> {
	let found = find::song(lookup, recording, title, length, mbid).await?;

	Ok(Outcome::of(
		record::run(path, mbid, &found, length, recommend)?,
		Some(&found.url),
	))
}
