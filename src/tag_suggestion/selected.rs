use std::{collections::HashSet, path::Path};

use listen_clock::Clock;

use super::{
	mapping,
	model::{self, Kit},
	select::{self, Suggestion},
	vocabulary,
};

pub(super) fn selected(
	audio: &Path,
	program: &Path,
	cache_root: &Path,
	carried: &HashSet<String>,
	kit: &Kit<'_>,
	clock: &dyn Clock,
) -> miette::Result<Vec<Suggestion>> {
	let scores = model::scores(audio, program, cache_root, kit)?;
	let vocabulary = vocabulary::load(cache_root, kit.agent, kit.endpoint, clock)?;

	Ok(select::select(
		mapping::genres(&scores, &vocabulary),
		carried,
	))
}
