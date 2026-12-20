use crate::{open, prompt};

use super::{
	declare::declare, desk::Desk, find, head_start::head_start, lookup::Lookup, measured::Measured,
	outcome::Outcome, output,
};

pub(super) async fn run<'lookup>(
	lookup: &Lookup<'lookup>,
	desk: &mut Desk<'_>,
	measured: &Measured<'_>,
) -> miette::Result<Outcome<'lookup>> {
	let song = find::song(
		lookup,
		measured.recording,
		&measured.title,
		measured.length,
		measured.mbid,
	)
	.await?;
	let pending = head_start(lookup, desk, measured, &song.url)?;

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

	Ok(Outcome::of(
		declare(desk, measured.mbid)?,
		Some(&song.url),
		pending,
	))
}
