use crate::args::RecommendSource;

pub(super) const fn collaborative_filtering(source: RecommendSource) -> bool {
	matches!(
		source,
		RecommendSource::All | RecommendSource::CollaborativeFiltering
	)
}

pub(super) const fn forecast(source: RecommendSource) -> bool {
	matches!(source, RecommendSource::All | RecommendSource::Forecast)
}

pub(super) const fn forecast_only(source: RecommendSource) -> bool {
	matches!(source, RecommendSource::Forecast)
}

pub(super) const fn island(source: RecommendSource) -> bool {
	matches!(source, RecommendSource::All | RecommendSource::Island)
}

pub(super) const fn island_only(source: RecommendSource) -> bool {
	matches!(source, RecommendSource::Island)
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

pub(super) const fn weekly(source: RecommendSource) -> bool {
	matches!(
		source,
		RecommendSource::All
			| RecommendSource::WeeklyExploration
			| RecommendSource::WeeklyExplorationLastWeek
			| RecommendSource::WeeklyExplorationCurrentWeek
	)
}
