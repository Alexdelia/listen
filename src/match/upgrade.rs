use super::{
	desk::Desk, find, head_start::head_start, lookup::Lookup, measured::Measured, outcome::Outcome,
	record,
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

	Ok(Outcome::of(
		record::run(lookup, desk, measured, &song)?,
		Some(&song.url),
		pending,
	))
}
