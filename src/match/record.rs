use super::{
	declare::declare, desk::Desk, find::Found, lookup::Lookup, measured::Measured, output,
};

pub(super) fn run(
	lookup: &Lookup<'_>,
	desk: &mut Desk<'_>,
	measured: &Measured<'_>,
	song: &Found,
) -> miette::Result<bool> {
	output::found(desk.out, song, measured.length)?;
	output::musicbrainz(
		desk.out,
		lookup.run,
		&lookup.endpoint.musicbrainz_web,
		measured.mbid,
		&song.url,
	)?;

	declare(desk, measured.mbid)
}
