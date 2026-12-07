use crate::args::RecommendSource;

use super::exploration::{CURRENT_WEEK, Exploration, LAST_WEEK};

pub(super) fn choose(found: &[Exploration], source: RecommendSource) -> Vec<&Exploration> {
	match source {
		RecommendSource::CollaborativeFiltering
		| RecommendSource::ListenBrainz
		| RecommendSource::Island
		| RecommendSource::Forecast => Vec::new(),
		RecommendSource::All | RecommendSource::WeeklyExploration => found.iter().rev().collect(),
		RecommendSource::WeeklyExplorationLastWeek => found.get(LAST_WEEK).into_iter().collect(),
		RecommendSource::WeeklyExplorationCurrentWeek => {
			found.get(CURRENT_WEEK).into_iter().collect()
		}
	}
}
