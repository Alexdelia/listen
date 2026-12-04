use std::path::Path;

use console::Term;
use musicbrainz_rs::{MusicBrainzClient, entity::recording::Recording};

use crate::{open, prompt};

use super::{declare, find, outcome::Outcome, output};

pub(super) async fn run(
	client: &MusicBrainzClient,
	recording: &Recording,
	title: &str,
	length: i64,
	path: &Path,
	mbid: &str,
	recommend: bool,
) -> miette::Result<Outcome> {
	let found = find::song(client, recording, title, length, mbid).await?;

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
