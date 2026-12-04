use crate::{
	args::RecommendSource,
	recommend::selection::{
		collaborative_filtering, forecast, forecast_only, island, island_only, listen_count,
		tolerates_missing_weekly, weekly,
	},
};

const USERNAME_SOURCE: [RecommendSource; 4] = [
	RecommendSource::CollaborativeFiltering,
	RecommendSource::WeeklyExploration,
	RecommendSource::WeeklyExplorationLastWeek,
	RecommendSource::WeeklyExplorationCurrentWeek,
];

#[test]
fn all_walks_every_source_of_a_username() {
	assert!(weekly(RecommendSource::All));
	assert!(collaborative_filtering(RecommendSource::All));
}

#[test]
fn a_weekly_source_leaves_collaborative_filtering_out() {
	for source in [
		RecommendSource::WeeklyExploration,
		RecommendSource::WeeklyExplorationLastWeek,
		RecommendSource::WeeklyExplorationCurrentWeek,
	] {
		assert!(weekly(source));
		assert!(!collaborative_filtering(source));
	}
}

#[test]
fn collaborative_filtering_asks_for_no_playlist() {
	assert!(!weekly(RecommendSource::CollaborativeFiltering));
	assert!(collaborative_filtering(
		RecommendSource::CollaborativeFiltering
	));
}

#[test]
fn listenbrainz_is_the_only_listen_count_source() {
	assert!(listen_count(RecommendSource::ListenBrainz));
	assert!(listen_count(RecommendSource::All));

	for source in USERNAME_SOURCE {
		assert!(!listen_count(source));
	}
}

#[test]
fn an_explicit_week_makes_a_missing_playlist_fatal() {
	assert!(!tolerates_missing_weekly(
		RecommendSource::WeeklyExplorationLastWeek
	));
	assert!(!tolerates_missing_weekly(
		RecommendSource::WeeklyExplorationCurrentWeek
	));
}

#[test]
fn a_broad_source_tolerates_a_missing_playlist() {
	assert!(tolerates_missing_weekly(RecommendSource::All));
	assert!(tolerates_missing_weekly(RecommendSource::WeeklyExploration));
}

#[test]
fn all_walks_forecast_too() {
	assert!(forecast(RecommendSource::All));
	assert!(forecast(RecommendSource::Forecast));
	assert!(!forecast(RecommendSource::Island));
	assert!(forecast_only(RecommendSource::Forecast));
	assert!(!forecast_only(RecommendSource::All));
}

#[test]
fn all_walks_island_too() {
	assert!(island(RecommendSource::All));
	assert!(island(RecommendSource::Island));
	assert!(!island(RecommendSource::Forecast));
	assert!(island_only(RecommendSource::Island));
	assert!(!island_only(RecommendSource::All));
}
