use std::path::Path;

use crate::{
	env::{self, Var},
	library::{playlist, recording},
	r#match,
	meta_brainz::limiter,
	music_brainz::auth,
	world::World,
};

use super::{
	filter::LibraryDir, place::Place, refreshed::refreshed, session::session, wiring::Wiring,
};

pub(crate) fn run(world: &mut World, path: &Path, refresh_metadata: bool) -> miette::Result<()> {
	let place = Place {
		cache: &listen_cache::root,
		declaration: path,
		library: LibraryDir {
			playlist: Path::new(playlist::DIR),
			recording: Path::new(recording::DIR),
		},
	};

	if refresh_metadata {
		return refreshed(world, &place, &limiter());
	}

	env::load()?;

	session(world, &place, &wiring(), &limiter())
}

fn wiring() -> Wiring {
	Wiring {
		credential: auth::client,
		env: env::get,
		is_song: youtube_music_song,
		rating: env::enabled_unless_off(Var::MusicBrainzRating),
	}
}

fn youtube_music_song(url: &str) -> bool {
	r#match::is_song(url).unwrap_or(false)
}
