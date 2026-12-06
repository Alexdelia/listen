use std::sync::Arc;

use async_std::task::block_on;
use console::Term;
use indicatif::ProgressBar;

use crate::{
	bar, declaration::parse, draw_target::draw_target, meta_brainz::Limiter, music_brainz,
	world::World,
};

use super::{gain, place::Place, refresh};

pub(super) fn refreshed(
	world: &mut World,
	place: &Place<'_>,
	limiter: &Limiter,
) -> miette::Result<()> {
	gain::ready(world.run.as_ref())?;
	let list = parse::parse(place.declaration)?;
	let agent = listen_agent::agent_on(Arc::clone(&world.clock));
	let client = music_brainz::client(&world.endpoint, &agent, limiter);

	walked(&world.bar, "metadata", "green").and_then(|bar| {
		block_on(refresh::metadata::run(
			&list,
			&client,
			&mut refresh::Walk {
				bar: &bar,
				err: &mut *world.err,
				recording_dir: place.library.recording,
			},
		))
	})?;

	walked(&world.bar, "gain", "white").map_or_else(Err, |bar| {
		refresh::gain::run(
			&list,
			world.run.as_ref(),
			&mut refresh::Walk {
				bar: &bar,
				err: &mut *world.err,
				recording_dir: place.library.recording,
			},
		)
	})
}

fn walked(term: &Term, title: &str, color: &str) -> miette::Result<ProgressBar> {
	bar::template(title, color)
		.map(|style| ProgressBar::with_draw_target(Some(0), draw_target(term)).with_style(style))
}
