use std::{collections::HashSet, io::Write, path::Path};

use listen_process::Halt;
use musicbrainz_rs::entity::recording::Recording;

use crate::{declaration::Source, endpoint::Remote};

use super::{
	heard::Heard,
	model::{self, Kit, Log},
	screen::Screen,
	select::Suggestion,
	selected::selected,
	suggester::Suggester,
	upvote::{self, Ballot},
};

pub(super) fn finished(
	suggester: &Suggester<'_>,
	cache_root: &Path,
	source: Source,
	carried: &HashSet<String>,
	heard: Heard,
	out: &mut dyn Write,
	err: &mut dyn Write,
) -> miette::Result<()> {
	let suggestions = match heard {
		Heard::Suggested(suggestions) => suggestions,
		Heard::Unbuilt { audio, planned } => {
			let Some(suggestions) =
				built_then_selected(suggester, cache_root, carried, &audio, &planned, out)?
			else {
				return Ok(());
			};
			suggestions
		}
	};

	offered(suggester, cache_root, source, &suggestions, out, err)
}

fn built_then_selected(
	suggester: &Suggester<'_>,
	cache_root: &Path,
	carried: &HashSet<String>,
	audio: &Path,
	planned: &Log,
	out: &mut dyn Write,
) -> miette::Result<Option<Vec<Suggestion>>> {
	let screen = Screen::attached(&suggester.bar);
	let mut kit = Kit {
		agent: &suggester.agent,
		endpoint: &suggester.endpoint,
		halt: &Halt::default(),
		out,
		run: suggester.run.as_ref(),
		screen: &screen,
		term: &suggester.term,
	};
	let Some(program) = model::agreed(cache_root, &mut kit, planned)? else {
		return Ok(None);
	};

	selected(
		audio,
		&program,
		cache_root,
		carried,
		&kit,
		suggester.clock.as_ref(),
	)
	.map(Some)
}

fn offered(
	suggester: &Suggester<'_>,
	cache_root: &Path,
	source: Source,
	suggestions: &[Suggestion],
	out: &mut dyn Write,
	err: &mut dyn Write,
) -> miette::Result<()> {
	upvote::offer(
		source,
		suggestions,
		&mut Ballot {
			cache_root,
			credential: suggester.credential,
			err,
			out,
			remote: Remote {
				agent: &suggester.status_kept,
				clock: suggester.clock.as_ref(),
				endpoint: &suggester.endpoint,
				limiter: &suggester.limiter,
			},
			run: suggester.run.as_ref(),
			term: &suggester.term,
		},
	)
}

pub(super) fn carried(recording: &Recording) -> HashSet<String> {
	let genres = recording.genres.iter().flatten().map(|genre| &genre.name);
	let tags = recording.tags.iter().flatten().map(|tag| &tag.name);

	genres
		.chain(tags)
		.map(|name| name.trim().to_lowercase())
		.collect()
}
