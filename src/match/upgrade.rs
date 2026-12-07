use super::{desk::Desk, find, lookup::Lookup, measured::Measured, outcome::Outcome, record};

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

	Ok(Outcome::of(
		record::run(lookup, desk, measured, &song)?,
		Some(&song.url),
	))
}
