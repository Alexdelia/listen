use std::path::Path;

use console::Term;
use musicbrainz_rs::entity::recording::Recording;

use crate::{open, prompt};

use super::{declare, find, lookup::Lookup, outcome::Outcome, output};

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

	output::found(&found.info, length);
	output::url(&found.url);
	open::open(&listen_process::System, &found.url)?;

	if !prompt::confirm(&Term::stderr(), "song match", true)? {
		return Ok(Outcome::Declined);
	}
	output::musicbrainz(mbid, &found.url)?;

	Ok(Outcome::of(
		declare::run(path, mbid, recommend)?,
		Some(&found.url),
	))
}
