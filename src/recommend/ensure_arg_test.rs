use crate::{
	args::{GRANULARITY, IslandArg, POPULARITY_DAMP, RecommendSource},
	declaration::Source,
	recommend::ensure_arg::ensure_arg,
};

const TUNED_GRANULARITY: f64 = GRANULARITY * 2.0;

const USERNAME_SOURCE: [RecommendSource; 4] = [
	RecommendSource::CollaborativeFiltering,
	RecommendSource::WeeklyExploration,
	RecommendSource::WeeklyExplorationLastWeek,
	RecommendSource::WeeklyExplorationCurrentWeek,
];

fn no_arg() -> IslandArg {
	IslandArg {
		popularity_damp: POPULARITY_DAMP,
		granularity: GRANULARITY,
		island: None,
		ask: false,
		seed: Vec::new(),
		genre: Vec::new(),
		allow_known_artist: false,
		backtest: false,
	}
}

#[test]
fn an_island_flag_needs_a_source_that_reaches_the_index() {
	for source in USERNAME_SOURCE {
		assert!(
			ensure_arg(
				source,
				&IslandArg {
					ask: true,
					..no_arg()
				}
			)
			.is_err()
		);
	}
}

#[test]
fn all_takes_the_island_flags_it_can_hand_to_the_index() {
	ensure_arg(
		RecommendSource::All,
		&IslandArg {
			ask: true,
			granularity: TUNED_GRANULARITY,
			..no_arg()
		},
	)
	.unwrap();
}

#[test]
fn a_negative_damp_is_refused_by_every_island_source() {
	for source in [RecommendSource::All, RecommendSource::Island] {
		assert!(
			ensure_arg(
				source,
				&IslandArg {
					popularity_damp: -1.0_f32,
					..no_arg()
				}
			)
			.is_err()
		);
	}
}

#[test]
fn a_granularity_of_zero_is_refused_by_every_island_source() {
	for source in [RecommendSource::All, RecommendSource::Island] {
		assert!(
			ensure_arg(
				source,
				&IslandArg {
					granularity: 0.0_f64,
					..no_arg()
				}
			)
			.is_err()
		);
	}
}

#[test]
fn allowing_known_artists_needs_a_source_that_reaches_the_index() {
	let keep = IslandArg {
		allow_known_artist: true,
		..no_arg()
	};

	for source in USERNAME_SOURCE {
		assert!(ensure_arg(source, &keep).is_err());
	}
	for source in [RecommendSource::All, RecommendSource::Island] {
		ensure_arg(source, &keep).unwrap();
	}
}

#[test]
fn a_pinned_island_cannot_also_be_built() {
	for source in [RecommendSource::All, RecommendSource::Island] {
		assert!(
			ensure_arg(
				source,
				&IslandArg {
					island: Some("touhou".to_owned()),
					seed: vec![Source::from_bytes([2; 16])],
					..no_arg()
				}
			)
			.is_err()
		);
		assert!(
			ensure_arg(
				source,
				&IslandArg {
					island: Some("touhou".to_owned()),
					genre: vec!["eurobeat".to_owned()],
					..no_arg()
				}
			)
			.is_err()
		);
	}
}

#[test]
fn a_built_island_cannot_also_be_split() {
	for source in [RecommendSource::All, RecommendSource::Island] {
		assert!(
			ensure_arg(
				source,
				&IslandArg {
					granularity: TUNED_GRANULARITY,
					seed: vec![Source::from_bytes([2; 16])],
					..no_arg()
				}
			)
			.is_err()
		);
		assert!(
			ensure_arg(
				source,
				&IslandArg {
					granularity: TUNED_GRANULARITY,
					genre: vec!["eurobeat".to_owned()],
					..no_arg()
				}
			)
			.is_err()
		);
	}
}

#[test]
fn a_pinned_island_is_still_detected_at_the_asked_granularity() {
	ensure_arg(
		RecommendSource::Island,
		&IslandArg {
			granularity: TUNED_GRANULARITY,
			island: Some("touhou".to_owned()),
			..no_arg()
		},
	)
	.unwrap();
}

#[test]
fn forecast_refuses_the_flags_that_only_shape_islands() {
	for arg in [
		IslandArg {
			ask: true,
			..no_arg()
		},
		IslandArg {
			genre: vec!["touhou".to_owned()],
			..no_arg()
		},
		IslandArg {
			granularity: TUNED_GRANULARITY,
			..no_arg()
		},
	] {
		assert!(ensure_arg(RecommendSource::Forecast, &arg).is_err());
	}
}

#[test]
fn forecast_takes_known_artists_and_the_backtest() {
	ensure_arg(
		RecommendSource::Forecast,
		&IslandArg {
			allow_known_artist: true,
			backtest: true,
			..no_arg()
		},
	)
	.unwrap();
}

#[test]
fn the_backtest_needs_source_forecast() {
	for source in [
		RecommendSource::All,
		RecommendSource::Island,
		RecommendSource::CollaborativeFiltering,
	] {
		assert!(
			ensure_arg(
				source,
				&IslandArg {
					backtest: true,
					..no_arg()
				}
			)
			.is_err()
		);
	}
}

#[test]
fn a_built_island_at_the_default_granularity_is_taken() {
	for source in [RecommendSource::All, RecommendSource::Island] {
		ensure_arg(
			source,
			&IslandArg {
				seed: vec![Source::from_bytes([2; 16])],
				..no_arg()
			},
		)
		.unwrap();
		ensure_arg(
			source,
			&IslandArg {
				genre: vec!["eurobeat".to_owned()],
				..no_arg()
			},
		)
		.unwrap();
	}
}

#[test]
fn a_username_source_takes_an_arg_with_no_island_flag() {
	for source in USERNAME_SOURCE {
		ensure_arg(source, &no_arg()).unwrap();
	}
}
