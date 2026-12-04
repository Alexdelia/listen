use miette::miette;

use crate::args::{GRANULARITY, IslandArg, POPULARITY_DAMP, RecommendSource};

use super::{refusal::needs, selection};

pub(super) fn ensure_arg(source: RecommendSource, arg: &IslandArg) -> miette::Result<()> {
	if arg.backtest && !selection::forecast_only(source) {
		return Err(needs("--backtest", RecommendSource::Forecast, source));
	}

	if selection::forecast_only(source) {
		return ensure_forecast_arg(arg);
	}

	if selection::island(source) {
		return ensure_island_arg(arg);
	}

	ensure_no_island_arg(source, arg)
}

fn ensure_island_arg(arg: &IslandArg) -> miette::Result<()> {
	if let Some(built_by) = built_by(arg) {
		ensure_built_island_arg(arg, built_by)?;
	}

	if arg.popularity_damp < 0.0_f32 {
		return Err(miette!(
			help = "0 leaves popularity alone, 0.6 is the discovery setting, higher digs further",
			"--popularity-damp cannot be negative"
		));
	}

	if arg.granularity <= 0.0_f64 {
		return Err(miette!("--granularity has to be above zero"));
	}

	Ok(())
}

const fn tuned_popularity_damp(arg: &IslandArg) -> bool {
	arg.popularity_damp.to_bits() != POPULARITY_DAMP.to_bits()
}

const fn tuned_granularity(arg: &IslandArg) -> bool {
	arg.granularity.to_bits() != GRANULARITY.to_bits()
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

const fn island_only_flag(arg: &IslandArg) -> [(&'static str, bool); 6] {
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
	let Some((flag, _)) = island_only_flag(arg).into_iter().find(|&(_, given)| given) else {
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
		.find(|&(_, given)| given)
	else {
		return Ok(());
	};

	Err(needs(flag, RecommendSource::Island, source))
}
