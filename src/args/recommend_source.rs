use clap::{ValueEnum, builder::PossibleValue};

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum RecommendSource {
	All,
	CollaborativeFiltering,
	Forecast,
	Island,
	#[serde(rename = "listenbrainz")]
	ListenBrainz,
	WeeklyExploration,
	WeeklyExplorationCurrentWeek,
	WeeklyExplorationLastWeek,
}

impl ValueEnum for RecommendSource {
	fn to_possible_value(&self) -> Option<PossibleValue> {
		let (name, help) = match *self {
			Self::All => ("all", "alternate between every source that fits the target"),
			Self::CollaborativeFiltering => (
				"collaborative-filtering",
				"the raw collaborative filtering recording list",
			),
			Self::Forecast => (
				"forecast",
				"the q you would give each recording, forecast from every declared q and calibrated on past picks, needs a built index",
			),
			Self::Island => (
				"island",
				"taste islands from the local listenbrainz index, needs a built index",
			),
			Self::ListenBrainz => (
				"listenbrainz",
				"the most listened recording of an artist, needs an MBID",
			),
			Self::WeeklyExploration => (
				"weekly-exploration",
				"both kept weekly exploration playlists, last week first",
			),
			Self::WeeklyExplorationCurrentWeek => (
				"weekly-exploration-current-week",
				"the latest weekly exploration playlist",
			),
			Self::WeeklyExplorationLastWeek => (
				"weekly-exploration-last-week",
				"the second to last weekly exploration playlist",
			),
		};

		Some(PossibleValue::new(name).help(help))
	}

	fn value_variants<'variant>() -> &'variant [Self] {
		&[
			Self::All,
			Self::Island,
			Self::Forecast,
			Self::CollaborativeFiltering,
			Self::ListenBrainz,
			Self::WeeklyExploration,
			Self::WeeklyExplorationLastWeek,
			Self::WeeklyExplorationCurrentWeek,
		]
	}
}
