use std::{collections::HashSet, sync::Arc};

use listen_process::{Halt, Halting};
use miette::miette;
use musicbrainz_rs::entity::recording::Recording;

use crate::{
	declaration::Source,
	r#match::{Pending, Suggest},
};

use super::{hearing::Hearing, job, screen::Screen, settled::Settled, suggester::Suggester};

impl Suggest for Suggester<'_> {
	fn start(&self, recording: &Recording, url: Option<&str>) -> Box<dyn Pending + '_> {
		if !self.enabled {
			return Box::new(Settled::Off);
		}
		let Some(streaming) = url else {
			return Box::new(Settled::Unlinked);
		};

		match hearing(self, recording, streaming) {
			Ok(hearing) => job::start(self, hearing),
			Err(failure) => Box::new(Settled::Failed(failure)),
		}
	}
}

fn hearing(suggester: &Suggester<'_>, recording: &Recording, url: &str) -> miette::Result<Hearing> {
	let source = recording
		.id
		.parse::<Source>()
		.map_err(|error| miette!("{id} is not an mbid\n{error}", id = recording.id))?;
	let cache_root = (suggester.cache)()?;
	let halt = Halt::default();

	Ok(Hearing {
		agent: suggester.agent.clone(),
		cache_root,
		carried: carried(recording),
		clock: Arc::clone(&suggester.clock),
		endpoint: suggester.endpoint.clone(),
		env: suggester.env,
		halt: halt.clone(),
		run: Arc::new(Halting::new(Arc::clone(&suggester.run), halt)),
		screen: Arc::new(Screen::detached(&suggester.bar)),
		source,
		term: suggester.term.clone(),
		url: url.to_owned(),
	})
}

pub(super) fn carried(recording: &Recording) -> HashSet<String> {
	let genres = recording.genres.iter().flatten().map(|genre| &genre.name);
	let tags = recording.tags.iter().flatten().map(|tag| &tag.name);

	genres
		.chain(tags)
		.map(|name| name.trim().to_lowercase())
		.collect()
}
