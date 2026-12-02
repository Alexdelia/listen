use miette::miette;

use clap::ValueEnum;

use crate::args::{GRANULARITY, IslandArg, POPULARITY_DAMP, RecommendSort, RecommendSource};

use super::target::Target;

pub(super) const fn island(source: RecommendSource) -> bool {
	matches!(source, RecommendSource::All | RecommendSource::Island)
}

pub(super) const fn island_only(source: RecommendSource) -> bool {
	matches!(source, RecommendSource::Island)
}

pub(super) const fn forecast(source: RecommendSource) -> bool {
	matches!(source, RecommendSource::All | RecommendSource::Forecast)
}

pub(super) const fn forecast_only(source: RecommendSource) -> bool {
	matches!(source, RecommendSource::Forecast)
}

pub(super) fn ensure_local_target(
	source: RecommendSource,
	sort: RecommendSort,
	target: Option<&str>,
) -> miette::Result<()> {
	if let Some(target) = target {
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

pub(super) fn ensure_arg(source: RecommendSource, arg: &IslandArg) -> miette::Result<()> {
	if arg.backtest && !forecast_only(source) {
		return Err(needs("--backtest", RecommendSource::Forecast, source));
	}

	if forecast_only(source) {
		return ensure_forecast_arg(arg);
	}

	if island(source) {
		return ensure_island_arg(arg);
	}

	ensure_no_island_arg(source, arg)
}

fn ensure_island_arg(arg: &IslandArg) -> miette::Result<()> {
	if let Some(built_by) = built_by(arg) {
		ensure_built_island_arg(arg, built_by)?;
	}

	if arg.popularity_damp < 0.0 {
		return Err(miette!(
			help = "0 leaves popularity alone, 0.6 is the discovery setting, higher digs further",
			"--popularity-damp cannot be negative"
		));
	}

	if arg.granularity <= 0.0 {
		return Err(miette!("--granularity has to be above zero"));
	}

	Ok(())
}

fn tuned_popularity_damp(arg: &IslandArg) -> bool {
	arg.popularity_damp != POPULARITY_DAMP
}

fn tuned_granularity(arg: &IslandArg) -> bool {
	arg.granularity != GRANULARITY
}

const fn built_by(arg: &IslandArg) -> Option<&'static str> {
	if !arg.seed.is_empty() {
		return Some("--seed");
	}

	if !arg.genre.is_empty() {
		return Some("--genre");
	}

	None
}

fn ensure_built_island_arg(arg: &IslandArg, built_by: &str) -> miette::Result<()> {
	if arg.island.is_some() {
		return Err(miette!(
			help = format!("{built_by} already says which recording the island is made of"),
			"--island cannot pin an island built by {built_by}"
		));
	}

	if tuned_granularity(arg) {
		return Err(miette!(
			help = "granularity only tunes the islands detected out of the whole declaration",
			"--granularity cannot split an island built by {built_by}"
		));
	}

	Ok(())
}

fn island_only_flag(arg: &IslandArg) -> [(&'static str, bool); 6] {
	[
		("--island", arg.island.is_some()),
		("--ask", arg.ask),
		("--seed", !arg.seed.is_empty()),
		("--genre", !arg.genre.is_empty()),
		("--popularity-damp", tuned_popularity_damp(arg)),
		("--granularity", tuned_granularity(arg)),
	]
}

fn ensure_forecast_arg(arg: &IslandArg) -> miette::Result<()> {
	let Some((flag, _)) = island_only_flag(arg).into_iter().find(|(_, given)| *given) else {
		return Ok(());
	};

	Err(needs(
		flag,
		RecommendSource::Island,
		RecommendSource::Forecast,
	))
}

fn ensure_no_island_arg(source: RecommendSource, arg: &IslandArg) -> miette::Result<()> {
	let Some((flag, _)) = island_only_flag(arg)
		.into_iter()
		.chain([("--allow-known-artist", arg.allow_known_artist)])
		.find(|(_, given)| *given)
	else {
		return Ok(());
	};

	Err(needs(flag, RecommendSource::Island, source))
}

fn needs(flag: &str, wanted: RecommendSource, source: RecommendSource) -> miette::Report {
	miette!(
		help = format!("run with --source {wanted}", wanted = name(&wanted)),
		"{flag} needs source {wanted}, not {source}",
		wanted = name(&wanted),
		source = name(&source)
	)
}

pub(super) const fn weekly(source: RecommendSource) -> bool {
	matches!(
		source,
		RecommendSource::All
			| RecommendSource::WeeklyExploration
			| RecommendSource::WeeklyExplorationLastWeek
			| RecommendSource::WeeklyExplorationCurrentWeek
	)
}

pub(super) const fn collaborative_filtering(source: RecommendSource) -> bool {
	matches!(
		source,
		RecommendSource::All | RecommendSource::CollaborativeFiltering
	)
}

pub(super) const fn listen_count(source: RecommendSource) -> bool {
	matches!(source, RecommendSource::All | RecommendSource::ListenBrainz)
}

pub(super) const fn tolerates_missing_weekly(source: RecommendSource) -> bool {
	matches!(
		source,
		RecommendSource::All | RecommendSource::WeeklyExploration
	)
}

pub(super) fn ensure(
	source: RecommendSource,
	sort: RecommendSort,
	target: &Target,
) -> miette::Result<()> {
	let (fits, need) = match target {
		Target::Username(_) => (
			weekly(source) || collaborative_filtering(source),
			"an artist mbid, not a username",
		),
		Target::Artist(_) => (listen_count(source), "a username, not an mbid"),
	};

	if !fits {
		return Err(miette!(
			"source {source} needs {need}",
			source = name(&source)
		));
	}

	if sort != RecommendSort::Popularity && !matches!(target, Target::Artist(_)) {
		return Err(miette!(
			help = "only the recordings of an artist carry a release date to sort on",
			"sort {sort} needs an artist mbid, not a username",
			sort = name(&sort)
		));
	}

	Ok(())
}

fn name<T: ValueEnum>(value: &T) -> String {
	value
		.to_possible_value()
		.map_or_else(String::new, |value| value.get_name().to_string())
}
