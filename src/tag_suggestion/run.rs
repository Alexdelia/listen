use std::{
	collections::HashSet,
	io::Write,
	path::{Path, PathBuf},
	sync::Arc,
};

use console::style;
use miette::{IntoDiagnostic as _, miette};
use musicbrainz_rs::entity::recording::Recording;

use crate::{bar, declaration::Source, endpoint::Remote, env::Var, prefetch::Prefetch};

use super::{
	mapping,
	model::{self, Kit},
	output, select,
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
	let audio = prefetched(suggester, &cache_root, source, streaming)?;
	let agent = listen_agent::agent_on(Arc::clone(&suggester.clock));

	let Some(scores) = model::scores(
		&audio,
		&cache_root,
		&mut Kit {
			agent: &agent,
			bar: &suggester.bar,
			endpoint: &suggester.endpoint,
			out: &mut *out,
			run: suggester.run.as_ref(),
			term: &suggester.term,
		},
	)?
	else {
		return Ok(());
	};

	let vocabulary = vocabulary::load(
		&cache_root,
		&agent,
		&suggester.endpoint,
		suggester.clock.as_ref(),
	)?;
	let suggestions = select::select(mapping::genres(&scores, &vocabulary), &carried(recording));

	offered(suggester, &cache_root, source, &suggestions, out, err)
}

fn prefetched(
	suggester: &Suggester<'_>,
	cache_root: &Path,
	source: Source,
	url: &str,
) -> miette::Result<PathBuf> {
	bar::spinner("prefetch", "blue", &suggester.bar).map_or_else(Err, |spinner| {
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
	let agent = listen_agent::status_kept_agent_on(Arc::clone(&suggester.clock));

	upvote::offer(
		source,
		suggestions,
		&mut Ballot {
			cache_root,
			credential: suggester.credential,
			err,
			out,
			remote: Remote {
				agent: &agent,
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
