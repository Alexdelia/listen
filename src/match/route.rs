use super::{
	desk::Desk,
	keep,
	link::{self, Streaming},
	linked::{self, Linked},
	lookup::Lookup,
	measured::Measured,
	no_link,
	outcome::Outcome,
	output, record, upgrade,
};

pub(super) async fn route(
	lookup: &Lookup<'_>,
	desk: &mut Desk<'_>,
	measured: &Measured<'_>,
) -> miette::Result<Outcome> {
	match link::streaming(measured.recording) {
		None => no_link::run(lookup, desk, measured).await,
		Some(already @ (Streaming::SoundCloud | Streaming::Bandcamp)) => {
			output::already_linked(desk.out, already.name())?;

			Ok(Outcome::of(
				keep::run(lookup.run, desk, measured, None)?,
				link::url(measured.recording, &already).as_deref(),
			))
		}
		Some(Streaming::YouTubeMusic(ids)) => youtube_music(lookup, desk, measured, ids).await,
	}
}

async fn youtube_music(
	lookup: &Lookup<'_>,
	desk: &mut Desk<'_>,
	measured: &Measured<'_>,
	ids: Vec<String>,
) -> miette::Result<Outcome> {
	match linked::resolve(lookup, ids)? {
		Linked::Song(song) => Ok(Outcome::of(
			keep::run(lookup.run, desk, measured, Some(&song))?,
			Some(&song.url),
		)),
		Linked::Replacement(song) => Ok(Outcome::of(
			record::run(lookup, desk, measured, &song)?,
			Some(&song.url),
		)),
		Linked::Video => upgrade::run(lookup, desk, measured).await,
		Linked::Dead => no_link::run(lookup, desk, measured).await,
	}
}
