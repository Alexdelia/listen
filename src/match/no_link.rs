use crate::{open, prompt};

use super::{
	declare::declare, desk::Desk, find, lookup::Lookup, measured::Measured, outcome::Outcome,
	output,
};

pub(super) async fn run(
	lookup: &Lookup<'_>,
	desk: &mut Desk<'_>,
	measured: &Measured<'_>,
) -> miette::Result<Outcome> {
	let song = find::song(
		lookup,
		measured.recording,
		&measured.title,
		measured.length,
		measured.mbid,
	)
	.await?;

	output::found(desk.out, &song, measured.length)?;
	open::open(lookup.run, &song.url)?;

	if !prompt::confirm(desk.term, "song match", true)? {
		return Ok(Outcome::Declined);
	}
	output::musicbrainz(
		desk.out,
		lookup.run,
		&lookup.endpoint.musicbrainz_web,
		measured.mbid,
		&song.url,
	)?;

	Ok(Outcome::of(declare(desk, measured.mbid)?, Some(&song.url)))
}
