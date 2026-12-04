use chrono::NaiveDate;

use crate::{
	args::RecommendSource,
	recommend::weekly::{
		choose::choose,
		exploration::{Exploration, explorations},
		test_support::{BARE_EXTENSION, CREATED_FOR, date},
	},
};

fn weeks(chosen: &[&Exploration]) -> Vec<NaiveDate> {
	chosen.iter().map(|exploration| exploration.week).collect()
}

#[test]
fn collaborative_filtering_chooses_no_playlist() {
	let found = explorations(CREATED_FOR).unwrap_or_default();

	assert!(choose(&found, RecommendSource::CollaborativeFiltering).is_empty());
}

#[test]
fn all_chooses_last_week_before_current_week() {
	let found = explorations(CREATED_FOR).unwrap_or_default();

	assert_eq!(
		weeks(&choose(&found, RecommendSource::All)),
		vec![date(2026, 7, 12), date(2026, 7, 28)]
	);
}

#[test]
fn weekly_exploration_chooses_last_week_before_current_week() {
	let found = explorations(CREATED_FOR).unwrap_or_default();

	assert_eq!(
		weeks(&choose(&found, RecommendSource::WeeklyExploration)),
		vec![date(2026, 7, 12), date(2026, 7, 28)]
	);
}

#[test]
fn last_week_chooses_the_second_newest_playlist() {
	let found = explorations(CREATED_FOR).unwrap_or_default();

	assert_eq!(
		weeks(&choose(&found, RecommendSource::WeeklyExplorationLastWeek)),
		vec![date(2026, 7, 12)]
	);
}

#[test]
fn current_week_chooses_the_newest_playlist() {
	let found = explorations(CREATED_FOR).unwrap_or_default();

	assert_eq!(
		weeks(&choose(
			&found,
			RecommendSource::WeeklyExplorationCurrentWeek
		)),
		vec![date(2026, 7, 28)]
	);
}

#[test]
fn a_single_playlist_leaves_last_week_empty() {
	let found = explorations(BARE_EXTENSION).unwrap_or_default();

	assert!(choose(&found, RecommendSource::WeeklyExplorationLastWeek).is_empty());
}
