use super::{
	desk::Desk,
	head_start::head_start,
	keep,
	link::{self, Streaming},
	linked::{self, Linked},
	lookup::Lookup,
	measured::Measured,
	no_link,
	outcome::Outcome,
	output, record, upgrade,
};

pub(super) async fn route<'lookup>(
	lookup: &Lookup<'lookup>,
	desk: &mut Desk<'_>,
	measured: &Measured<'_>,
) -> miette::Result<Outcome<'lookup>> {
	match link::streaming(measured.recording) {
		None => no_link::run(lookup, desk, measured).await,
		Some(already @ (Streaming::SoundCloud | Streaming::Bandcamp)) => {
			output::already_linked(desk.out, already.name())?;
			let url = link::url(measured.recording, &already);
			let pending = match url.as_deref() {
				Some(known) => head_start(lookup, desk, measured, known)?,
				None => None,
			};

			Ok(Outcome::of(
				keep::run(lookup.run, desk, measured, None)?,
				url.as_deref(),
				pending,
			))
		}
		Some(Streaming::YouTubeMusic(ids)) => youtube_music(lookup, desk, measured, ids).await,
	}
}

async fn youtube_music<'lookup>(
	lookup: &Lookup<'lookup>,
	desk: &mut Desk<'_>,
	measured: &Measured<'_>,
	ids: Vec<String>,
) -> miette::Result<Outcome<'lookup>> {
	match linked::resolve(lookup, ids)? {
		Linked::Song(song) => {
			let pending = head_start(lookup, desk, measured, &song.url)?;

			Ok(Outcome::of(
				keep::run(lookup.run, desk, measured, Some(&song))?,
				Some(&song.url),
				pending,
			))
		}
		Linked::Replacement(song) => {
			let pending = head_start(lookup, desk, measured, &song.url)?;

			Ok(Outcome::of(
				record::run(lookup, desk, measured, &song)?,
				Some(&song.url),
				pending,
			))
		}
		Linked::Video => upgrade::run(lookup, desk, measured).await,
		Linked::Dead => no_link::run(lookup, desk, measured).await,
	}
}
