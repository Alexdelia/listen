use std::{io, path::PathBuf};

use crate::{bar, env::Var, prefetch::Prefetch};

use super::{
	hearing::Hearing,
	model::{self, Kit, Log, Program},
	select::Suggestion,
	selected::selected,
};

pub(super) enum Heard {
	Suggested(Vec<Suggestion>),
	Unbuilt { audio: PathBuf, planned: Log },
}

pub(super) fn heard(hearing: &Hearing) -> miette::Result<Heard> {
	let audio = prefetched(hearing)?;
	let mut sink = io::sink();
	let kit = Kit {
		agent: &hearing.agent,
		endpoint: &hearing.endpoint,
		halt: &hearing.halt,
		out: &mut sink,
		run: hearing.run.as_ref(),
		screen: &hearing.screen,
		term: &hearing.term,
	};

	match model::ready(&hearing.cache_root, &kit)? {
		Program::Built(program) => selected(
			&audio,
			&program,
			&hearing.cache_root,
			&hearing.carried,
			&kit,
			hearing.clock.as_ref(),
		)
		.map(Heard::Suggested),
		Program::Unbuilt(planned) => Ok(Heard::Unbuilt { audio, planned }),
	}
}

fn prefetched(hearing: &Hearing) -> miette::Result<PathBuf> {
	hearing
		.screen
		.bar(|target| bar::spinner("prefetch", "blue", target))
		.map_or_else(Err, |spinner| {
			let audio = fetched(hearing);
			spinner.finish_and_clear();

			audio
		})
}

fn fetched(hearing: &Hearing) -> miette::Result<PathBuf> {
	Prefetch::in_cache(&hearing.cache_root).fetch(
		hearing.source,
		&hearing.url,
		hearing.run.as_ref(),
		&|| (hearing.env)(Var::SoundcloudClientId),
	)
}
