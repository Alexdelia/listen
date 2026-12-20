use std::{
	collections::HashSet,
	io::Write,
	path::{Path, PathBuf},
};

use console::style;
use listen_process::Halt;
use miette::{IntoDiagnostic as _, miette};
use musicbrainz_rs::entity::recording::Recording;

use crate::{bar, declaration::Source, endpoint::Remote, env::Var, prefetch::Prefetch};

use super::{
	mapping,
	model::{self, Kit, Program},
	output,
	screen::Screen,
	select,
	suggester::Suggester,
	upvote::{self, Ballot},
	vocabulary,
};

pub(super) fn run(
	suggester: &Suggester<'_>,
	recording: &Recording,
	url: Option<&str>,
	out: &mut dyn Write,
	err: &mut dyn Write,
) -> miette::Result<()> {
	let Some(streaming) = url else {
		return writeln!(
			out,
			"{}  {}",
			style(&output::LABEL).bold(),
			style("no streaming url to listen to").dim()
		)
		.into_diagnostic();
	};

	let source = recording
		.id
		.parse::<Source>()
		.map_err(|error| miette!("{id} is not an mbid\n{error}", id = recording.id))?;
	let cache_root = (suggester.cache)()?;
	let screen = Screen::attached(&suggester.bar);
	let audio = prefetched(suggester, &screen, &cache_root, source, streaming)?;

	let mut kit = Kit {
		agent: &suggester.agent,
		endpoint: &suggester.endpoint,
		halt: &Halt::default(),
		out: &mut *out,
		run: suggester.run.as_ref(),
		screen: &screen,
		term: &suggester.term,
	};
	let program = match model::ready(&cache_root, &kit)? {
		Program::Built(program) => program,
		Program::Unbuilt(planned) => {
			let Some(program) = model::agreed(&cache_root, &mut kit, &planned)? else {
				return Ok(());
			};
			program
		}
	};
	let scores = model::scores(&audio, &program, &cache_root, &kit)?;

	let vocabulary = vocabulary::load(
		&cache_root,
		&suggester.agent,
		&suggester.endpoint,
		suggester.clock.as_ref(),
	)?;
	let suggestions = select::select(mapping::genres(&scores, &vocabulary), &carried(recording));

	offered(suggester, &cache_root, source, &suggestions, out, err)
}

fn prefetched(
	suggester: &Suggester<'_>,
	screen: &Screen,
	cache_root: &Path,
	source: Source,
	url: &str,
) -> miette::Result<PathBuf> {
	screen
		.bar(|target| bar::spinner("prefetch", "blue", target))
		.map_or_else(Err, |spinner| {
			let audio =
				Prefetch::in_cache(cache_root).fetch(source, url, suggester.run.as_ref(), &|| {
					(suggester.env)(Var::SoundcloudClientId)
				});
			spinner.finish_and_clear();

			audio
		})
}

fn offered(
	suggester: &Suggester<'_>,
	cache_root: &Path,
	source: Source,
	suggestions: &[select::Suggestion],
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
