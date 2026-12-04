use crate::{
	args::{RecommendSort, RecommendSource},
	recommend::refusal::{name, needs},
};

#[test]
fn a_choice_is_named_the_way_the_command_line_spells_it() {
	assert_eq!(
		name(&RecommendSource::WeeklyExploration),
		"weekly-exploration"
	);
	assert_eq!(name(&RecommendSort::Newest), "newest");
}

#[test]
fn a_flag_needing_another_source_says_which_to_run_with() {
	let error = needs(
		"--backtest",
		RecommendSource::Forecast,
		RecommendSource::Island,
	);

	assert_eq!(
		error.to_string(),
		"--backtest needs source forecast, not island"
	);
	assert_eq!(
		error.help().unwrap().to_string(),
		"run with --source forecast"
	);
}
