use miette::miette;

use crate::args::{RecommendSort, RecommendSource};

use super::{refusal::name, selection};

pub(super) fn ensure_local_target(
	source: RecommendSource,
	sort: RecommendSort,
	asked: Option<&str>,
) -> miette::Result<()> {
	if let Some(target) = asked {
		return Err(miette!(
			help = "it reads the declaration and the local index, never a listenbrainz account",
			"source {source} takes no target, got {target}",
			source = name(&source)
		));
	}

	if sort != RecommendSort::Popularity {
		return Err(miette!(
			"sort {sort} needs an artist mbid, not source {source}",
			sort = name(&sort),
			source = name(&source)
		));
	}

	Ok(())
}

pub(super) fn ensure_username(source: RecommendSource, sort: RecommendSort) -> miette::Result<()> {
	if !(selection::weekly(source) || selection::collaborative_filtering(source)) {
		return Err(miette!(
			"source {source} needs an artist mbid, not a username",
			source = name(&source)
		));
	}

	if sort != RecommendSort::Popularity {
		return Err(miette!(
			help = "only the recordings of an artist carry a release date to sort on",
			"sort {sort} needs an artist mbid, not a username",
			sort = name(&sort)
		));
	}

	Ok(())
}

pub(super) fn ensure_artist(source: RecommendSource) -> miette::Result<()> {
	if !selection::listen_count(source) {
		return Err(miette!(
			"source {source} needs a username, not an mbid",
			source = name(&source)
		));
	}

	Ok(())
}
